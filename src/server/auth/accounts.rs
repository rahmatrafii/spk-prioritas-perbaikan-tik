use axum::http::{HeaderMap, HeaderValue};
use serde::Deserialize;
use sqlx::{PgPool, Postgres, Transaction};

use super::{
    AuthConfig, AuthError, Role, SESSION_SECONDS, SessionUser, password, random_bytes, token_hash,
};

#[derive(Deserialize)]
pub(super) struct Credentials {
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub(super) struct NewAccount {
    pub username: String,
    pub name: String,
    pub role: Role,
    pub password: String,
}

#[derive(Deserialize)]
pub(super) struct AccountChanges {
    pub name: String,
    pub role: Role,
    pub active: bool,
    pub password: String,
}

pub(super) struct Account {
    pub id: i64,
    pub username: String,
    pub name: String,
    pub role: Role,
    pub active: bool,
}

type AccountRow = (i64, String, String, String, bool);

impl TryFrom<AccountRow> for Account {
    type Error = AuthError;

    fn try_from((id, username, name, role, active): AccountRow) -> Result<Self, AuthError> {
        Ok(Self {
            id,
            username,
            name,
            role: Role::parse(&role)?,
            active,
        })
    }
}

fn normalize_username(username: &str) -> Result<String, AuthError> {
    let username = username.trim().to_ascii_lowercase();
    if (3..=64).contains(&username.len())
        && username.as_bytes()[0].is_ascii_alphanumeric()
        && username
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
    {
        Ok(username)
    } else {
        Err(AuthError::Invalid(
            "Gunakan 3–64 huruf atau angka pada nama pengguna. Tanda titik, garis bawah, dan tanda hubung boleh setelah karakter pertama.",
        ))
    }
}

fn account_name(name: &str) -> Result<&str, AuthError> {
    let name = name.trim();
    if (1..=100).contains(&name.chars().count()) && !name.chars().any(char::is_control) {
        Ok(name)
    } else {
        Err(AuthError::Invalid("Isi nama dengan 1–100 karakter."))
    }
}

pub(super) async fn login(
    pool: &PgPool,
    config: &AuthConfig,
    headers: &HeaderMap,
    form: Credentials,
) -> Result<HeaderValue, AuthError> {
    let username = normalize_username(&form.username).map_err(|_| AuthError::Unauthenticated)?;
    let account = sqlx::query_as::<_, (i64, Vec<u8>)>(
        "SELECT id, kata_sandi_hash FROM pengguna WHERE username = $1 AND aktif",
    )
    .bind(username)
    .fetch_optional(pool)
    .await?;
    if !password::matches(
        form.password,
        account.as_ref().map(|(_, hash)| hash.clone()),
    )
    .await?
    {
        return Err(AuthError::Unauthenticated);
    }
    let (id, hash) = account.ok_or(AuthError::Unauthenticated)?;

    let token = random_bytes::<32>()?
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let cookie = config.cookie(&token, SESSION_SECONDS)?;
    let mut tx = pool.begin().await?;
    let result = sqlx::query(
        "WITH akun AS (
             SELECT id FROM pengguna WHERE id = $1 AND kata_sandi_hash = $2 AND aktif FOR UPDATE
         )
         INSERT INTO sesi_pengguna (pengguna_id, token_hash, kedaluwarsa_pada)
         SELECT id, $3, now() + $4::int * interval '1 second' FROM akun",
    )
    .bind(id)
    .bind(hash)
    .bind(token_hash(&token))
    .bind(SESSION_SECONDS)
    .execute(&mut *tx)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AuthError::Unauthenticated);
    }
    sqlx::query("DELETE FROM sesi_pengguna WHERE pengguna_id = $1 AND kedaluwarsa_pada <= now()")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    if let Some(previous) = config.session_hash(headers) {
        sqlx::query("DELETE FROM sesi_pengguna WHERE token_hash = $1")
            .bind(previous)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(cookie)
}

pub(super) async fn logout(pool: &PgPool, user: SessionUser) -> Result<(), AuthError> {
    sqlx::query("DELETE FROM sesi_pengguna WHERE token_hash = $1")
        .bind(user.session_hash)
        .execute(pool)
        .await?;
    Ok(())
}

pub(super) async fn list(pool: &PgPool) -> Result<Vec<Account>, AuthError> {
    sqlx::query_as::<_, AccountRow>(
        "SELECT id, username, nama, peran_kode, aktif FROM pengguna ORDER BY username",
    )
    .fetch_all(pool)
    .await?
    .into_iter()
    .map(Account::try_from)
    .collect()
}

pub(super) async fn get(pool: &PgPool, id: i64) -> Result<Account, AuthError> {
    sqlx::query_as::<_, AccountRow>(
        "SELECT id, username, nama, peran_kode, aktif FROM pengguna WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(AuthError::NotFound)?
    .try_into()
}

// Serialize role/status changes so two admins cannot disable each other.
async fn admin_transaction<'a>(
    pool: &'a PgPool,
    admin: &SessionUser,
) -> Result<Transaction<'a, Postgres>, AuthError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT kode FROM peran WHERE kode = 'admin' FOR UPDATE")
        .fetch_one(&mut *tx)
        .await?;
    let authorized: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM pengguna p JOIN sesi_pengguna s ON s.pengguna_id = p.id
             WHERE p.id = $1 AND s.token_hash = $2 AND s.kedaluwarsa_pada > now()
               AND p.aktif AND p.peran_kode = 'admin'
         )",
    )
    .bind(admin.id)
    .bind(&admin.session_hash)
    .fetch_one(&mut *tx)
    .await?;
    if authorized {
        Ok(tx)
    } else {
        Err(AuthError::Forbidden)
    }
}

async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    username: &str,
    name: &str,
    role: Role,
    password_hash: Vec<u8>,
) -> Result<bool, AuthError> {
    let result = sqlx::query(
        "INSERT INTO pengguna (username, nama, peran_kode, kata_sandi_hash)
         VALUES ($1, $2, $3, $4) ON CONFLICT (username) DO NOTHING",
    )
    .bind(username)
    .bind(name)
    .bind(role.code())
    .bind(password_hash)
    .execute(&mut **tx)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub(super) async fn create(
    pool: &PgPool,
    admin: &SessionUser,
    form: NewAccount,
) -> Result<(), AuthError> {
    let username = normalize_username(&form.username)?;
    let name = account_name(&form.name)?;
    let password_hash = password::hash(form.password).await?;
    let mut tx = admin_transaction(pool, admin).await?;
    if !insert(&mut tx, &username, name, form.role, password_hash).await? {
        return Err(AuthError::Conflict("Nama pengguna sudah digunakan."));
    }
    tx.commit().await?;
    Ok(())
}

pub(super) async fn update(
    pool: &PgPool,
    admin: &SessionUser,
    id: i64,
    form: AccountChanges,
) -> Result<(), AuthError> {
    let name = account_name(&form.name)?;
    if id == admin.id && (!form.active || form.role != Role::Admin) {
        return Err(AuthError::Invalid(
            "Akun yang sedang Anda pakai harus tetap aktif dan berperan Admin.",
        ));
    }
    let password_hash = if form.password.is_empty() {
        None
    } else {
        Some(password::hash(form.password).await?)
    };
    let mut tx = admin_transaction(pool, admin).await?;
    let (previous_role, was_active) = sqlx::query_as::<_, (String, bool)>(
        "SELECT peran_kode, aktif FROM pengguna WHERE id = $1 FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AuthError::NotFound)?;
    sqlx::query(
        "UPDATE pengguna SET nama = $2, peran_kode = $3, aktif = $4,
         kata_sandi_hash = COALESCE($5, kata_sandi_hash) WHERE id = $1",
    )
    .bind(id)
    .bind(name)
    .bind(form.role.code())
    .bind(form.active)
    .bind(&password_hash)
    .execute(&mut *tx)
    .await?;
    if previous_role != form.role.code() || was_active != form.active || password_hash.is_some() {
        sqlx::query("DELETE FROM sesi_pengguna WHERE pengguna_id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(())
}

pub async fn buat_akun_demo(pool: &PgPool) -> Result<(), Box<dyn std::error::Error>> {
    let mut demo_accounts = Vec::new();
    for role in Role::ALL {
        let env_key = format!("DEMO_{}_PASSWORD", role.code().to_ascii_uppercase());
        let secret = std::env::var(&env_key)
            .map_err(|_| format!("Isi {env_key} sebelum membuat akun demo."))?;
        let hash = password::hash(secret)
            .await
            .map_err(|error| format!("{env_key}: {error}"))?;
        demo_accounts.push((role, hash));
    }
    let mut tx = pool.begin().await?;
    let mut outcomes = Vec::new();
    for (role, hash) in demo_accounts {
        let username = format!("demo-{}", role.code());
        let name = format!("Demo {}", role.name());
        let created = insert(&mut tx, &username, &name, role, hash).await?;
        outcomes.push((username, created));
    }
    tx.commit().await?;
    for (username, created) in outcomes {
        let status = if created { "dibuat" } else { "sudah ada" };
        println!("{username} {status}");
    }
    Ok(())
}
