mod accounts;
mod password;
mod web;

pub(super) use web::{document, page as protected_page, page_error};

use std::{fmt, net::SocketAddr};

use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header, request::Parts},
    response::{IntoResponse, Response},
};
use ring::{
    digest,
    rand::{SecureRandom, SystemRandom},
};
use serde::Deserialize;
use sqlx::PgPool;

pub use accounts::buat_akun_demo;
pub use web::routes;

const SESSION_SECONDS: i32 = 8 * 60 * 60;

#[derive(Clone)]
pub struct AuthConfig {
    origin: String,
    secure: bool,
}

impl AuthConfig {
    pub fn from_env(address: SocketAddr) -> Result<Self, Box<dyn std::error::Error>> {
        let origin = match std::env::var("APP_ORIGIN") {
            Ok(origin) => origin,
            Err(std::env::VarError::NotPresent) if address.ip().is_loopback() => {
                format!("http://{address}")
            }
            Err(_) => return Err("Isi APP_ORIGIN dengan origin HTTPS aplikasi.".into()),
        };
        let uri: Uri = origin.parse()?;
        let secure = uri.scheme_str() == Some("https");
        let local_http = uri.scheme_str() == Some("http")
            && matches!(uri.host(), Some("localhost" | "127.0.0.1" | "[::1]"));
        let authority = uri
            .authority()
            .filter(|authority| !authority.as_str().contains('@'));
        let Some(authority) =
            authority.filter(|_| uri.query().is_none() && matches!(uri.path(), "" | "/"))
        else {
            return Err("APP_ORIGIN harus berupa origin, tanpa path atau query.".into());
        };
        if !secure && !local_http {
            return Err("APP_ORIGIN harus menggunakan HTTPS di luar localhost.".into());
        }
        let origin = format!("{}://{authority}", if secure { "https" } else { "http" });
        Ok(Self { origin, secure })
    }

    fn cookie_name(&self) -> &'static str {
        if self.secure {
            "__Host-spk_session"
        } else {
            "spk_session"
        }
    }

    fn cookie(&self, token: &str, max_age: i32) -> Result<HeaderValue, AuthError> {
        let secure = if self.secure { "; Secure" } else { "" };
        HeaderValue::from_str(&format!(
            "{}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}",
            self.cookie_name()
        ))
        .map_err(|_| AuthError::Internal)
    }

    fn session_hash(&self, headers: &HeaderMap) -> Option<Vec<u8>> {
        let token = headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|header| header.to_str().ok())
            .flat_map(|cookies| cookies.split(';'))
            .filter_map(|cookie| cookie.trim().split_once('='))
            .find_map(|(name, token)| (name == self.cookie_name()).then_some(token))?;
        (token.len() == 64 && token.bytes().all(|byte| byte.is_ascii_hexdigit()))
            .then(|| token_hash(token))
    }
}

fn token_hash(token: &str) -> Vec<u8> {
    digest::digest(&digest::SHA256, token.as_bytes())
        .as_ref()
        .to_vec()
}

fn random_bytes<const N: usize>() -> Result<[u8; N], AuthError> {
    let mut bytes = [0; N];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| AuthError::Internal)?;
    Ok(bytes)
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Admin,
    Penilai,
    Pimpinan,
}

impl Role {
    const ALL: [Self; 3] = [Self::Admin, Self::Penilai, Self::Pimpinan];

    pub fn code(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Penilai => "penilai",
            Self::Pimpinan => "pimpinan",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::Penilai => "Penilai",
            Self::Pimpinan => "Pimpinan",
        }
    }

    fn parse(code: &str) -> Result<Self, AuthError> {
        Self::ALL
            .into_iter()
            .find(|role| role.code() == code)
            .ok_or(AuthError::Internal)
    }

    fn allows(self, access: Access) -> bool {
        match access {
            Access::ManageAccounts | Access::ManageConfiguration => self == Self::Admin,
            Access::ManageDevices | Access::WriteAssessments | Access::RunWeightedProduct => {
                matches!(self, Self::Admin | Self::Penilai)
            }
            Access::ReadConfiguration
            | Access::ReadResults
            | Access::ExportResults
            | Access::Predict => true,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Access {
    ManageAccounts,
    ManageConfiguration,
    ReadConfiguration,
    ManageDevices,
    WriteAssessments,
    RunWeightedProduct,
    ReadResults,
    ExportResults,
    Predict,
}

#[derive(Clone)]
pub struct SessionUser {
    pub id: i64,
    pub name: String,
    pub role: Role,
    session_hash: Vec<u8>,
}

impl SessionUser {
    pub fn require(&self, access: Access) -> Result<(), AuthError> {
        if self.role.allows(access) {
            Ok(())
        } else {
            Err(AuthError::Forbidden)
        }
    }
}

impl<S: Send + Sync> FromRequestParts<S> for SessionUser {
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, AuthError> {
        let config = parts
            .extensions
            .get::<AuthConfig>()
            .ok_or(AuthError::Internal)?;
        let session_hash = config
            .session_hash(&parts.headers)
            .ok_or(AuthError::Unauthenticated)?;
        let pool = parts
            .extensions
            .get::<PgPool>()
            .ok_or(AuthError::Internal)?;
        let (id, name, role) = sqlx::query_as::<_, (i64, String, String)>(
            "SELECT p.id, p.nama, p.peran_kode FROM sesi_pengguna s
             JOIN pengguna p ON p.id = s.pengguna_id
             WHERE s.token_hash = $1 AND s.kedaluwarsa_pada > now() AND p.aktif",
        )
        .bind(&session_hash)
        .fetch_optional(pool)
        .await?
        .ok_or(AuthError::Unauthenticated)?;
        Ok(Self {
            id,
            name,
            role: Role::parse(&role)?,
            session_hash,
        })
    }
}

/// Require the configured browser origin on any request that changes data.
pub struct SameOrigin;

impl<S: Send + Sync> FromRequestParts<S> for SameOrigin {
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, AuthError> {
        let config = parts
            .extensions
            .get::<AuthConfig>()
            .ok_or(AuthError::Internal)?;
        if parts
            .headers
            .get(header::ORIGIN)
            .and_then(|value| value.to_str().ok())
            == Some(config.origin.as_str())
        {
            Ok(Self)
        } else {
            Err(AuthError::Forbidden)
        }
    }
}

#[derive(Debug)]
pub enum AuthError {
    Unauthenticated,
    Forbidden,
    Invalid(&'static str),
    NotFound,
    Conflict(&'static str),
    Busy,
    Internal,
}

impl AuthError {
    pub fn status(&self) -> StatusCode {
        match self {
            Self::Unauthenticated => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Busy => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl fmt::Display for AuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unauthenticated => "Masuk terlebih dahulu.",
            Self::Forbidden => "Anda tidak memiliki akses untuk tindakan ini.",
            Self::Invalid(message) | Self::Conflict(message) => message,
            Self::NotFound => "Akun tidak ditemukan.",
            Self::Busy => "Layanan sedang sibuk. Coba lagi sebentar.",
            Self::Internal => "Permintaan gagal diproses. Coba kembali.",
        })
    }
}

impl std::error::Error for AuthError {}

impl From<sqlx::Error> for AuthError {
    fn from(error: sqlx::Error) -> Self {
        eprintln!("F-01: operasi database gagal: {error}");
        Self::Internal
    }
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        (
            self.status(),
            [(header::CACHE_CONTROL, "no-store")],
            self.to_string(),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::{Access, Role};

    #[test]
    fn applies_the_prd_role_matrix() {
        let cases = [
            (Access::ManageAccounts, [true, false, false]),
            (Access::ManageConfiguration, [true, false, false]),
            (Access::ReadConfiguration, [true, true, true]),
            (Access::ManageDevices, [true, true, false]),
            (Access::WriteAssessments, [true, true, false]),
            (Access::RunWeightedProduct, [true, true, false]),
            (Access::ReadResults, [true, true, true]),
            (Access::ExportResults, [true, true, true]),
            (Access::Predict, [true, true, true]),
        ];
        for (access, expected) in cases {
            assert_eq!(Role::ALL.map(|role| role.allows(access)), expected);
        }
    }
}
