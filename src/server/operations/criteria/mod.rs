use crate::{icons::icon, server::ui::workspace};
mod data;
mod item;

use crate::server::auth::{Access, AuthError, SameOrigin, SessionUser, page_error, protected_page};
use axum::{
    Extension, Form, Router,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use item::{Item, Scale};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::PgPool;

pub(super) fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/kriteria", get(index).post(create))
        .route("/kriteria/{id}", get(detail).post(rename))
        .route("/kriteria/{id}/aktifkan", post(activate))
        .route("/kriteria/{id}/hapus", post(remove))
        .route(
            "/kriteria/{version}/butir",
            get(item::editor).post(item::save),
        )
        .route(
            "/kriteria/{version}/butir/{item}",
            get(item::editor).post(item::save),
        )
        .route("/kriteria/{version}/butir/{item}/hapus", post(item::remove))
}

fn redirect(id: i64) -> Response {
    Redirect::to(&format!("/kriteria/{id}")).into_response()
}

fn back(id: Option<i64>) -> impl IntoView {
    let (path, label) = match id {
        Some(id) => (format!("/kriteria/{id}"), "Kembali ke rincian versi"),
        None => ("/kriteria".to_owned(), "Kembali ke daftar versi"),
    };
    view! { <p class="access-nav"><a href=path>{icon("arrow-left")}{label}</a></p> }
}

fn failure(error: AuthError, id: Option<i64>) -> Response {
    let text = match error {
        AuthError::NotFound => "Versi atau kriteria tidak ditemukan.".to_owned(),
        _ => error.to_string(),
    };
    protected_page(
        "Kriteria dan skala",
        error.status(),
        view! {
            <h1>"Periksa konfigurasi"</h1>
            <p role="alert" class="access-error">{text}</p>
            {back(id)}
        },
    )
}

#[derive(Deserialize)]
struct VersionForm {
    nama: String,
    #[serde(default)]
    sumber: String,
}

fn valid_name(value: &str) -> bool {
    (1..=100).contains(&value.trim().chars().count()) && !value.trim().chars().any(char::is_control)
}

async fn create(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<VersionForm>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    if !valid_name(&form.nama) {
        return Ok(failure(
            AuthError::Invalid("Isi nama versi dengan 1–100 karakter."),
            None,
        ));
    }
    let source = if form.sumber.is_empty() {
        None
    } else {
        Some(
            form.sumber
                .parse::<i64>()
                .map_err(|_| AuthError::Invalid("Pilih sumber versi yang tersedia."))?,
        )
    };
    Ok(
        match data::create(&pool, user.id, form.nama.trim(), source).await {
            Ok(id) => redirect(id),
            Err(err) => failure(err, None),
        },
    )
}

async fn rename(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(form): Form<VersionForm>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let mut tx = pool.begin().await?;
    if let Err(err) = data::draft(&mut tx, id).await {
        return Ok(failure(err, None));
    }
    if !valid_name(&form.nama) {
        return Ok(failure(
            AuthError::Invalid("Isi nama versi dengan 1–100 karakter."),
            Some(id),
        ));
    }
    sqlx::query("UPDATE versi_kriteria SET nama=$1,diubah_pada=now() WHERE id=$2")
        .bind(form.nama.trim())
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(redirect(id))
}

async fn remove(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let mut tx = pool.begin().await?;
    if let Err(err) = data::draft(&mut tx, id).await {
        return Ok(failure(err, None));
    }
    sqlx::query("DELETE FROM versi_kriteria WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Redirect::to("/kriteria").into_response())
}

async fn activate(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let mut tx = data::version_tx(&pool).await?;
    if let Err(err) = data::draft(&mut tx, id).await {
        return Ok(failure(err, None));
    }
    let items = data::items(&mut tx, id).await?;
    if let Some(reason) = problem(&items) {
        return Ok(protected_page(
            "Aktivasi ditolak",
            StatusCode::UNPROCESSABLE_ENTITY,
            view! {
                <h1>"Aktivasi ditolak"</h1><p class="access-error" role="alert">{reason}</p>
                {back(Some(id))}
            },
        ));
    }
    sqlx::query(
        "UPDATE versi_kriteria SET status='nonaktif',diubah_pada=now() WHERE status='aktif'",
    )
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE versi_kriteria SET status='aktif',diubah_pada=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(redirect(id))
}

fn problem(items: &[Item]) -> Option<String> {
    if items.is_empty() {
        return Some("Tambahkan kriteria beserta skalanya sebelum mengaktifkan versi ini.".into());
    }
    items.iter().find_map(Item::problem)
}

type Version = (i64, i32, String, String, bool);

async fn index(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
) -> Result<Response, AuthError> {
    show(user, &pool, None).await
}
async fn detail(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    show(user, &pool, Some(id)).await
}

async fn show(
    user: Result<SessionUser, AuthError>,
    pool: &PgPool,
    id: Option<i64>,
) -> Result<Response, AuthError> {
    let user = match user {
        Ok(user) => user,
        Err(e) => return Ok(page_error(e)),
    };
    user.require(Access::ReadConfiguration)?;
    let admin = user.require(Access::ManageConfiguration).is_ok();
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await?;
    let versions = sqlx::query_as::<_, Version>(
        "SELECT v.id,v.nomor,v.nama,v.status,
            v.status='draft' AND NOT EXISTS(SELECT 1 FROM penilaian WHERE versi_id=v.id)
            AND NOT EXISTS(SELECT 1 FROM proses_wp WHERE versi_id=v.id)
         FROM versi_kriteria v WHERE ($1 OR v.status='aktif') AND ($2::bigint IS NULL OR v.id=$2)
         ORDER BY (v.status='aktif') DESC,v.nomor DESC",
    )
    .bind(admin)
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let selected = versions.iter().find(|v| id.is_some() || v.3 == "aktif");
    let content = if let Some(version) = selected {
        let items = data::items(&mut tx, version.0).await?;
        version_view(version, items).into_any()
    } else if id.is_some() {
        return Ok(if admin {
            failure(AuthError::NotFound, None)
        } else {
            page_error(AuthError::Forbidden)
        });
    } else {
        view! { <p role="status">"Belum ada versi aktif."</p> }.into_any()
    };
    tx.commit().await?;
    let management = (admin && id.is_none()).then(|| version_list(&versions));
    Ok(workspace(
        &user,
        "/kriteria",
        "Kriteria dan skala",
        StatusCode::OK,
        view! {
            {(id.is_some() && admin).then(||back(None))}
            <div class="heading"><div><h1>"Kriteria dan skala"</h1>
                <p>"Periksa versi, jenis dan bobot kriteria serta arti setiap nilai."</p>
            </div></div>
            {management}
            {content}
        },
    ))
}

fn status(state: &str) -> &'static str {
    match state {
        "aktif" => "Aktif",
        "draft" => "Draf",
        _ => "Nonaktif",
    }
}

fn version_list(versions: &[Version]) -> impl IntoView + use<> {
    let choices = versions
        .iter()
        .filter(|v| v.3 != "draft")
        .map(|v| {
            view! {
                <option value=v.0.to_string()>{format!("Salin versi {} · {}",v.1,v.2)}</option>
            }
        })
        .collect_view();
    let rows = versions
        .iter()
        .map(|v| {
            view! {
                <li class="inv-line">
                    <a class="row-link" href=format!("/kriteria/{}",v.0)>{icon("layers")}{format!("Versi {} · {}",v.1,v.2)}</a>
                    <span class="inv-state" class:inv-archived={v.3=="nonaktif"} class:draft={v.3=="draft"}>{status(&v.3)}</span>
                </li>
            }
        })
        .collect_view();
    view! {
        <details class="cr-panel" open=versions.is_empty()>
            <summary>"Buat draf versi"</summary>
            <form class="access-form cr-editor" action="/kriteria" method="post">
                <label for="vnama">"Nama versi"</label>
                <input id="vnama" name="nama" required maxlength="100" pattern=r".*\S.*"/>
                <label for="sumber">"Mulai dari"</label>
                <select id="sumber" name="sumber"><option value="">"Draf kosong"</option>{choices}</select>
                <small>"Perubahan pada salinan tidak memengaruhi versi asal."</small>
                <button>{icon("plus")}"Buat draf"</button>
            </form>
        </details>
        <h2>"Daftar versi"</h2>
        <ul class="access-list">{rows}</ul>
    }
}

fn version_view(v: &Version, items: Vec<Item>) -> impl IntoView + use<> {
    let (id, number, name, state, editable) = v;
    let id = *id;
    let editable = *editable;
    let title = format!("Versi {number} · {name}");
    let notice = editable.then(|| problem(&items)).flatten();
    let ready = editable && notice.is_none();
    let rename=editable.then(||view!{
        <details class="cr-panel">
            <summary>"Ubah nama versi"</summary>
            <form class="access-form cr-editor" method="post" action=format!("/kriteria/{id}")>
                <label for="vnama">"Nama versi"</label>
                <input name="nama" id="vnama" value=name.clone() maxlength="100" required pattern=r".*\S.*"/>
                <button>{icon("save")}"Simpan nama"</button>
            </form>
        </details>
    });
    let cards=items.into_iter().map(|item|{
        let path=format!("/kriteria/{id}/butir/{}",item.id);
        let heading=format!("{}. {}",item.order,item.name);
        let description=format!("{} · {} · Bobot {}",item.code,item.kind,item.weight);
        let choices=item.scales.into_iter().map(|s|view!{
            <li><span><strong>{s.code}</strong>" · "{s.label}</span><span>{s.value}</span></li>
        }).collect_view();
        view!{
            <section class="cr-card">
                <h3>{heading}</h3>
                <p>{description}</p>
                <div class="inv-line"><strong>"Skala"</strong><strong>"Nilai"</strong></div>
                <ul>{choices}</ul>
                {editable.then(||view!{
                    <div class="cr-actions">
                        <a class="row-link" href=path.clone() aria-label=format!("Ubah {}",item.name)>{icon("pencil")}"Ubah"</a>
                        <details class="inv-archive">
                            <summary>"Hapus kriteria"</summary>
                            <form method="post" action=format!("{path}/hapus")>
                                <p>{format!("Hapus {} beserta skalanya dari draf?",item.name)}</p>
                                <button class="access-secondary">{icon("trash-2")}"Ya, hapus kriteria"</button>
                            </form>
                        </details>
                    </div>
                })}
            </section>
        }
    }).collect_view();
    view! {
        <section class="cr-version">
            <div class="inv-line">
                <h2>{title}</h2><span class="inv-state" class:inv-archived={state=="nonaktif"} class:draft={state=="draft"}>{status(state)}</span>
            </div>
            {rename}
            {(state=="draft" && !editable).then(||view!{<p>"Draf sudah dirujuk dan tidak dapat diubah."</p>})}
            {editable.then(||view!{
                <a class="access-button" href=format!("/kriteria/{id}/butir")>{icon("plus")}"Tambah kriteria"</a>
            })}
            {notice.map(|msg|view!{<p role="status">{msg}</p>})}
            <div class="cr-grid">{cards}</div>
            {ready.then(||view!{
                <details class="cr-panel">
                    <summary>"Aktifkan versi"</summary>
                    <p>"Penilaian baru akan memakai versi ini. Versi sebelumnya dan riwayat tetap tersimpan."</p>
                    <form method="post" action=format!("/kriteria/{id}/aktifkan")>
                        <button>{icon("circle-check")}"Ya, aktifkan versi"</button>
                    </form>
                </details>
            })}
            {editable.then(||view!{
                <details class="inv-archive">
                    <summary>"Hapus draf"</summary>
                    <form method="post" action=format!("/kriteria/{id}/hapus")>
                        <p>"Seluruh kriteria dan skala draf ini akan dihapus."</p>
                        <button class="access-secondary">{icon("trash-2")}"Ya, hapus draf"</button>
                    </form>
                </details>
            })}
        </section>
    }
}
