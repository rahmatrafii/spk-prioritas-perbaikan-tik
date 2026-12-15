use crate::{
    icons::{brand, icon},
    server::ui::workspace,
};
use axum::{
    Extension, Form, Router,
    extract::{DefaultBodyLimit, FromRequestParts, Path},
    http::{HeaderMap, HeaderValue, StatusCode, header, request::Parts},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use leptos::prelude::*;
use ring::digest::{SHA256, digest};
use sqlx::PgPool;
use std::sync::LazyLock;

use super::{
    Access, AuthConfig, AuthError, Role, SameOrigin, SessionUser,
    accounts::{self, Account, AccountChanges, Credentials, NewAccount},
};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/masuk", get(login_page).post(login))
        .route("/keluar", post(logout))
        .route("/dasbor", get(crate::server::dashboard::index))
        .route("/akun", get(accounts_page))
        .route("/akun/baru", get(new_account).post(create_account))
        .route("/akun/{id}", get(edit_account).post(update_account))
        .layer(DefaultBodyLimit::max(4096))
}

struct Admin(SessionUser);

impl<S: Send + Sync> FromRequestParts<S> for Admin {
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, AuthError> {
        let user = SessionUser::from_request_parts(parts, state).await?;
        user.require(Access::ManageAccounts)?;
        Ok(Self(user))
    }
}

pub(in crate::server) fn page(title: &str, status: StatusCode, content: impl IntoView) -> Response {
    document(
        title,
        status,
        view! { <main class="access-page">{content}</main> },
    )
}

// Authorize only the embedded UI helper. HTML parsers normalize CRLF to LF.
static SCRIPT: &str = include_str!("../ui.js");
static CSP: LazyLock<String> = LazyLock::new(|| {
    let code = SCRIPT.replace("\r\n", "\n");
    let hash = STANDARD.encode(digest(&SHA256, code.as_bytes()));
    format!(
        "default-src 'none'; style-src 'self'; script-src 'sha256-{hash}'; form-action 'self'; frame-ancestors 'none'; base-uri 'none'"
    )
});

pub(in crate::server) fn document(
    title: &str,
    status: StatusCode,
    content: impl IntoView,
) -> Response {
    let html = view! {
        <html lang="id">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{format!("{title} | SPK Lab TIK")}</title>
                <link rel="stylesheet" href="/pkg/spk-lab-tik.css"/>
            </head>
            <body>
                {content}
                <script inner_html=SCRIPT></script>
            </body>
        </html>
    }
    .to_html();
    (
        status,
        [
            (header::CACHE_CONTROL, "no-store"),
            (header::CONTENT_SECURITY_POLICY, CSP.as_str()),
        ],
        Html(format!("<!doctype html>{html}")),
    )
        .into_response()
}

pub(in crate::server) fn page_error(error: AuthError) -> Response {
    if matches!(error, AuthError::Unauthenticated) {
        return redirect("/masuk", None);
    }
    page(
        "Akses akun",
        error.status(),
        view! {
            {brand("/")}
            <h1>"Akses akun"</h1>
            <p role="alert">{error.to_string()}</p>
            <a class="access-button" href="/dasbor">{icon("arrow-left")}"Kembali ke dasbor"</a>
        },
    )
}

fn redirect(location: &'static str, cookie: Option<HeaderValue>) -> Response {
    let mut response = Redirect::to(location).into_response();
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    if let Some(cookie) = cookie {
        headers.insert(header::SET_COOKIE, cookie);
    }
    response
}

async fn login_page(user: Result<SessionUser, AuthError>) -> Response {
    match user {
        Ok(_) => redirect("/dasbor", None),
        Err(AuthError::Unauthenticated) => login_form(String::new(), None),
        Err(error) => page_error(error),
    }
}

fn login_form(username: String, error: Option<(StatusCode, String)>) -> Response {
    let status = error.as_ref().map_or(StatusCode::OK, |(status, _)| *status);
    page(
        "Masuk",
        status,
        view! {
            {brand("/")}
            <h1>"Masuk"</h1>
            <p>"Gunakan akun yang diberikan oleh Admin."</p>
            {error.map(|(_, message)| view! { <p class="access-error" role="alert">{message}</p> })}
            <form class="access-form sign-in" method="post" action="/masuk">
                <label for="username">"Nama pengguna"</label>
                <div class="field-icon">{icon("user-round")}<input id="username" name="username" value=username autocomplete="username" autocapitalize="none" spellcheck="false" maxlength="64" required/></div>
                <label for="password">"Kata sandi"</label>
                <div class="field-icon">{icon("lock-keyhole")}<input id="password" name="password" type="password" autocomplete="current-password" maxlength="128" required/></div>
                <button type="submit">"Masuk"{icon("log-in")}</button>
            </form>
        },
    )
}

async fn login(
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Extension(config): Extension<AuthConfig>,
    headers: HeaderMap,
    Form(form): Form<Credentials>,
) -> Response {
    let username = form.username.clone();
    match accounts::login(&pool, &config, &headers, form).await {
        Ok(cookie) => redirect("/dasbor", Some(cookie)),
        Err(AuthError::Unauthenticated) => login_form(
            username,
            Some((
                StatusCode::UNAUTHORIZED,
                "Nama pengguna atau kata sandi salah.".into(),
            )),
        ),
        Err(error) => login_form(username, Some((error.status(), error.to_string()))),
    }
}

async fn logout(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Extension(config): Extension<AuthConfig>,
) -> Result<Response, AuthError> {
    accounts::logout(&pool, user).await?;
    Ok(redirect("/masuk", Some(config.cookie("", 0)?)))
}

async fn accounts_page(
    admin: Result<Admin, AuthError>,
    Extension(pool): Extension<PgPool>,
) -> Response {
    let admin = match admin {
        Ok(Admin(user)) => user,
        Err(e) => return page_error(e),
    };
    let accounts = match accounts::list(&pool).await {
        Ok(accounts) => accounts,
        Err(error) => return page_error(error),
    };
    workspace(
        &admin,
        "/akun",
        "Kelola akun",
        StatusCode::OK,
        view! {
            <div class="heading">
                <div><h1>"Kelola akun"</h1><p>"Atur peran dan akses setiap pengguna."</p></div>
                <a class="access-button" href="/akun/baru">{icon("plus")}"Tambah akun"</a>
            </div>
            <ul class="access-list accounts">
                {accounts.into_iter().map(|account| view! {
                    <li>
                        <span class="avatar">{icon("user-round")}</span>
                        <div><strong>{account.name}</strong><p>{account.username}</p></div>
                        <span>{account.role.name()}</span>
                        <span class="inv-state" class:inv-archived=!account.active>{if account.active { "Aktif" } else { "Nonaktif" }}</span>
                        <a class="row-link" href=format!("/akun/{}",account.id)>{icon("pencil")}"Ubah"</a>
                    </li>
                }).collect_view()}
            </ul>
        },
    )
}

fn account_form(
    admin: &SessionUser,
    account: Account,
    edit: bool,
    error: Option<AuthError>,
) -> Response {
    let title = if edit { "Ubah akun" } else { "Tambah akun" };
    let action = if edit {
        format!("/akun/{}", account.id)
    } else {
        "/akun/baru".into()
    };
    let status = error.as_ref().map_or(StatusCode::OK, AuthError::status);
    workspace(
        admin,
        "/akun",
        title,
        status,
        view! {
            <p class="access-nav"><a href="/akun">{icon("arrow-left")}"Kembali ke daftar akun"</a></p>
            <h1>{title}</h1>
            {error.map(|error| view! { <p class="access-error" role="alert">{error.to_string()}</p> })}
            <form class="access-form" method="post" action=action>
                <label for="name">"Nama"</label>
                <input id="name" name="name" value=account.name maxlength="100" required/>
                {if edit {
                    view! { <p>"Nama pengguna " <strong>{account.username}</strong></p> }.into_any()
                } else {
                    view! {
                        <label for="username">"Nama pengguna"</label>
                        <input id="username" name="username" value=account.username autocomplete="off"
                            minlength="3" maxlength="64" required aria-describedby="username-help"/>
                        <small id="username-help">"Gunakan huruf dan angka. Titik, garis bawah, dan tanda hubung boleh setelah karakter pertama."</small>
                    }.into_any()
                }}
                <label for="role">"Peran"</label>
                <select id="role" name="role">
                {Role::ALL.into_iter().map(|role| {
                    let selected = account.role == role;
                    view! { <option value=role.code() selected=selected>{role.name()}</option> }
                }).collect_view()}
                </select>
                {edit.then(|| view! {
                    <label for="active">"Status"</label>
                    <select id="active" name="active">
                        <option value="true" selected=account.active>"Aktif"</option>
                        <option value="false" selected=!account.active>"Nonaktif"</option>
                    </select>
                })}
                <label for="password">{if edit { "Kata sandi baru" } else { "Kata sandi" }}</label>
                <input id="password" name="password" type="password" autocomplete="new-password"
                    minlength="12" maxlength="128" required=!edit aria-describedby="password-help"/>
                <small id="password-help">
                    {if edit { "Minimal 12 karakter. Kosongkan untuk memakai kata sandi saat ini." } else { "Minimal 12 karakter." }}
                </small>
                <button type="submit">{icon(if edit {"save"}else{"plus"})}{if edit { "Simpan perubahan" } else { "Tambah akun" }}</button>
            </form>
        },
    )
}

async fn new_account(admin: Result<Admin, AuthError>) -> Response {
    match admin {
        Ok(Admin(user)) => account_form(
            &user,
            Account {
                id: 0,
                username: String::new(),
                name: String::new(),
                role: Role::Penilai,
                active: true,
            },
            false,
            None,
        ),
        Err(error) => page_error(error),
    }
}

async fn create_account(
    Admin(admin): Admin,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<NewAccount>,
) -> Response {
    let draft = Account {
        id: 0,
        username: form.username.clone(),
        name: form.name.clone(),
        role: form.role,
        active: true,
    };
    match accounts::create(&pool, &admin, form).await {
        Ok(()) => redirect("/akun", None),
        Err(error) => account_form(&admin, draft, false, Some(error)),
    }
}

async fn edit_account(
    admin: Result<Admin, AuthError>,
    Path(id): Path<i64>,
    Extension(pool): Extension<PgPool>,
) -> Response {
    let admin = match admin {
        Ok(Admin(user)) => user,
        Err(e) => return page_error(e),
    };
    match accounts::get(&pool, id).await {
        Ok(account) => account_form(&admin, account, true, None),
        Err(error) => page_error(error),
    }
}

async fn update_account(
    Admin(admin): Admin,
    _origin: SameOrigin,
    Path(id): Path<i64>,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<AccountChanges>,
) -> Response {
    let mut draft = match accounts::get(&pool, id).await {
        Ok(account) => account,
        Err(error) => return page_error(error),
    };
    draft.name.clone_from(&form.name);
    draft.role = form.role;
    draft.active = form.active;
    match accounts::update(&pool, &admin, id, form).await {
        Ok(()) => redirect("/akun", None),
        Err(error) => account_form(&admin, draft, true, Some(error)),
    }
}
