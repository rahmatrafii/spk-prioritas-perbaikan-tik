use crate::{icons::icon, server::ui::workspace};
use std::collections::HashSet;

use axum::{
    Extension, Form, Router,
    extract::{Path, Query},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool, Row};

use crate::server::auth::{
    Access, AuthError, Role, SameOrigin, SessionUser, page_error, protected_page,
};
use crate::weighted_product::positive_finite;

pub(super) fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/penilaian", get(index).post(create))
        .route("/penilaian/{id}", post(save))
        .route("/penilaian/{id}/final", post(finalize))
}

struct Assessment {
    id: i64,
    device: String,
    location: String,
    date: String,
    reference: String,
    version: i32,
    draft: bool,
    owned: bool,
    fields: Vec<Criterion>,
}

struct Criterion {
    id: i64,
    name: String,
    selected: Option<i64>,
    choices: Vec<(i64, String)>,
    error: Option<&'static str>,
}

// Daftar dan validasi menggunakan konfigurasi versi penilaian, termasuk versi lama.
async fn load(
    conn: &mut PgConnection,
    user: &SessionUser,
    id: Option<i64>,
) -> Result<Vec<Assessment>, AuthError> {
    let rows = sqlx::query(
        "SELECT p.id, p.status='draft' AS draft, p.pengguna_id=$1 AS owned,
                d.kode || ' · ' || d.nama AS device, l.nama AS location,
                to_char(p.tanggal_pemeriksaan,'DD-MM-YYYY') AS date, p.referensi, v.nomor,
                c.id AS cid, c.nama_tampil, c.jenis, n.skala_id, s.id AS sid, s.kode,
                s.label, s.nilai_numerik::text AS nilai
         FROM penilaian p JOIN perangkat d ON d.id=p.perangkat_id
         JOIN lokasi l ON l.id=d.lokasi_id JOIN versi_kriteria v ON v.id=p.versi_id
         LEFT JOIN konfigurasi_kriteria c ON c.versi_id=p.versi_id
         LEFT JOIN nilai_penilaian n ON n.penilaian_id=p.id AND n.konfigurasi_id=c.id
         LEFT JOIN skala_penilaian s ON s.konfigurasi_id=c.id
            AND ((p.status='draft' AND p.pengguna_id=$1) OR s.id=n.skala_id)
         WHERE (p.pengguna_id=$1 OR $2) AND ($3::bigint IS NULL OR p.id=$3)
         ORDER BY p.id DESC,c.urutan,s.id",
    )
    .bind(user.id)
    .bind(user.role == Role::Admin)
    .bind(id)
    .fetch_all(conn)
    .await?;
    let mut list: Vec<Assessment> = Vec::new();
    for row in rows {
        let id = row.try_get("id")?;
        if list.last().is_none_or(|a| a.id != id) {
            list.push(Assessment {
                id,
                device: row.try_get("device")?,
                location: row.try_get("location")?,
                date: row.try_get("date")?,
                reference: row.try_get("referensi")?,
                version: row.try_get("nomor")?,
                draft: row.try_get("draft")?,
                owned: row.try_get("owned")?,
                fields: Vec::new(),
            });
        }
        let Some(cid) = row.try_get::<Option<i64>, _>("cid")? else {
            continue;
        };
        let fields = &mut list.last_mut().expect("baris penilaian").fields;
        if fields.last().is_none_or(|f| f.id != cid) {
            let name: String = row.try_get("nama_tampil")?;
            let kind: String = row.try_get("jenis")?;
            fields.push(Criterion {
                id: cid,
                name: format!("{name} ({kind})"),
                selected: row.try_get("skala_id")?,
                choices: Vec::new(),
                error: None,
            });
        }
        if let Some(sid) = row.try_get::<Option<i64>, _>("sid")? {
            let value: String = row.try_get("nilai")?;
            if value.parse::<f64>().is_ok_and(positive_finite) {
                let code: String = row.try_get("kode")?;
                let label: String = row.try_get("label")?;
                fields
                    .last_mut()
                    .expect("baris kriteria")
                    .choices
                    .push((sid, format!("{code} · {label} (nilai {value})")));
            }
        }
    }
    Ok(list)
}

#[derive(Deserialize)]
struct NewAssessment {
    perangkat_id: i64,
    versi_id: i64,
    referensi: Option<String>,
    tanggal_pemeriksaan: Option<String>,
}

fn redirect(id: i64) -> Response {
    Redirect::to(&format!("/penilaian?tersimpan={id}#p{id}")).into_response()
}

async fn create(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<NewAssessment>,
) -> Result<Response, AuthError> {
    user.require(Access::WriteAssessments)?;
    let reference = form.referensi.as_deref().unwrap_or_default().trim();
    if reference.chars().count() > 200 || reference.chars().any(char::is_control) {
        return Err(AuthError::Invalid(
            "Gunakan referensi maksimal 200 karakter tanpa karakter kontrol.",
        ));
    }
    if let Some(date) = &form.tanggal_pemeriksaan {
        let valid: bool = sqlx::query_scalar(
            "SELECT $1::text ~ '^[0-9]{4}-[0-9]{2}-[0-9]{2}$' AND pg_input_is_valid($1, 'date')",
        )
        .bind(date)
        .fetch_one(&pool)
        .await?;
        if !valid {
            return Err(AuthError::Invalid("Tanggal pemeriksaan tidak valid."));
        }
    }
    let id: Option<i64> = sqlx::query_scalar(
        "INSERT INTO penilaian(perangkat_id,versi_id,pengguna_id,referensi,tanggal_pemeriksaan)
         SELECT d.id,v.id,$3,$4,COALESCE($5::text::date,(now() AT TIME ZONE 'Asia/Jakarta')::date)
         FROM perangkat d CROSS JOIN versi_kriteria v
         WHERE d.id=$1 AND d.status='aktif' AND v.id=$2 AND v.status='aktif'
         FOR SHARE OF d,v RETURNING id",
    )
    .bind(form.perangkat_id)
    .bind(form.versi_id)
    .bind(user.id)
    .bind(reference)
    .bind(form.tanggal_pemeriksaan)
    .fetch_optional(&pool)
    .await?;
    match id {
        Some(id) => Ok(redirect(id)),
        None => Ok(problem(
            StatusCode::UNPROCESSABLE_ENTITY,
            "Perangkat atau versi kriteria sudah tidak aktif. Pilih kembali dari daftar terbaru.",
        )),
    }
}

type Fields = Vec<(String, String)>;

async fn save(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(fields): Form<Fields>,
) -> Result<Response, AuthError> {
    submit(user, &pool, id, fields, false).await
}

async fn finalize(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(fields): Form<Fields>,
) -> Result<Response, AuthError> {
    submit(user, &pool, id, fields, true).await
}

fn validate(criteria: &mut [Criterion], fields: Fields, finalize: bool) -> Result<bool, AuthError> {
    if criteria.is_empty() {
        return Err(AuthError::Invalid("Versi ini belum memiliki kriteria."));
    }
    let mut seen = HashSet::new();
    for (key, value) in fields {
        let id = key.strip_prefix("c-").and_then(|v| v.parse::<i64>().ok());
        let Some(field) = criteria.iter_mut().find(|f| Some(f.id) == id) else {
            return Err(AuthError::Invalid(
                "Kriteria tidak sesuai dengan versi penilaian.",
            ));
        };
        if !seen.insert(field.id) {
            field.selected = None;
            field.error = Some("Kirim hanya satu pilihan untuk kriteria ini.");
            continue;
        }
        field.selected = value
            .parse::<i64>()
            .ok()
            .filter(|id| field.choices.iter().any(|(sid, _)| sid == id));
        if !value.is_empty() && field.selected.is_none() {
            field.error = Some("Pilih nilai dari skala kriteria ini.");
        }
    }
    for field in criteria.iter_mut() {
        // Finalisasi wajib mengirim seluruh isian, tanpa memakai nilai lama sebagai pengganti.
        if finalize && !seen.contains(&field.id) {
            field.selected = None;
        }
        if field.error.is_none() && finalize && field.selected.is_none() {
            field.error = Some("Pilih nilai sebelum finalisasi.");
        }
    }
    Ok(criteria.iter().all(|f| f.error.is_none()))
}

async fn submit(
    user: SessionUser,
    pool: &PgPool,
    id: i64,
    fields: Fields,
    finalize: bool,
) -> Result<Response, AuthError> {
    user.require(Access::WriteAssessments)?;
    let mut tx = pool.begin().await?;
    let (owner, status): (i64, String) =
        sqlx::query_as("SELECT pengguna_id,status FROM penilaian WHERE id=$1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *tx)
            .await?
            .ok_or(AuthError::NotFound)?;
    if owner != user.id {
        return Err(AuthError::Forbidden);
    }
    if status != "draft" {
        return Ok(problem(
            StatusCode::CONFLICT,
            "Penilaian sudah final. Nilai tidak dapat diubah lagi.",
        ));
    }
    let mut assessment = load(&mut tx, &user, Some(id))
        .await?
        .pop()
        .ok_or(AuthError::NotFound)?;
    if !validate(&mut assessment.fields, fields, finalize)? {
        tx.rollback().await?;
        return Ok(workspace(
            &user,
            "/penilaian",
            "Periksa penilaian",
            StatusCode::UNPROCESSABLE_ENTITY,
            view! {
                <p class="access-nav"><a href="/penilaian">{icon("arrow-left")}"Kembali ke penilaian"</a></p>
                <h1>"Periksa penilaian"</h1>
                <p role="alert">"Perubahan belum disimpan. Periksa pilihan yang ditandai."</p>
                <ul class="access-list">{entry(assessment, false)}</ul>
            },
        ));
    }
    sqlx::query("DELETE FROM nilai_penilaian WHERE penilaian_id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    for field in assessment.fields {
        if let Some(sid) = field.selected {
            sqlx::query("INSERT INTO nilai_penilaian(penilaian_id,konfigurasi_id,skala_id) VALUES($1,$2,$3)")
                .bind(id).bind(field.id).bind(sid).execute(&mut *tx).await?;
        }
    }
    sqlx::query("UPDATE penilaian SET status=$2,diubah_pada=now() WHERE id=$1")
        .bind(id)
        .bind(if finalize { "final" } else { "draft" })
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(redirect(id))
}

fn problem(status: StatusCode, message: &'static str) -> Response {
    protected_page(
        "Periksa penilaian",
        status,
        view! {
            <h1>"Periksa penilaian"</h1><p class="access-error" role="alert">{message}</p>
            <a href="/penilaian">{icon("arrow-left")}"Kembali ke penilaian"</a>
        },
    )
}

fn entry(a: Assessment, saved: bool) -> impl IntoView {
    let id = a.id;
    let editable = a.draft && a.owned;
    let status = if a.draft { "Draf" } else { "Final" };
    let content = if editable {
        let first = a.fields.iter().find(|f| f.error.is_some()).map(|f| f.id);
        let fields = a.fields.into_iter().map(|field| {
            let key = format!("p{id}-c{}", field.id);
            let message = format!("{key}-error");
            let selected = field.selected;
            let options = field.choices.into_iter().map(|(sid, text)| view! {
                <option value=sid.to_string() selected={selected==Some(sid)}>{text}</option>
            }).collect_view();
            let invalid = field.error.is_some();
            view! {
                <label for=key.clone()>{field.name}</label>
                <select id=key name=format!("c-{}",field.id) autofocus={first==Some(field.id)}
                    aria-invalid=invalid.to_string() aria-describedby=invalid.then(||message.clone())>
                    <option value="" selected=selected.is_none()>"Belum dipilih"</option>
                    {options}
                </select>
                {field.error.map(|err|view!{<p id=message class="access-error">{err}</p>})}
            }
        }).collect_view();
        view! {
            <form class="access-form assessment-form" aria-label=format!("Nilai penilaian #{id}") method="post" action=format!("/penilaian/{id}")>
                {fields}
                <p>"Draf boleh belum lengkap. Finalisasi menyimpan pilihan saat ini dan mengunci penilaian."</p>
                <div class="inv-actions">
                    <button type="submit" class="access-secondary">{icon("save")}"Simpan draf"</button>
                    <button type="submit" formaction=format!("/penilaian/{id}/final")>{icon("lock-keyhole")}"Finalisasi"</button>
                </div>
            </form>
        }.into_any()
    } else {
        let fields = a
            .fields
            .into_iter()
            .map(|f| {
                let value = f
                    .choices
                    .into_iter()
                    .next()
                    .map_or_else(|| "Belum dipilih".to_owned(), |(_, text)| text);
                view! {<dt>{f.name}</dt><dd>{value}</dd>}
            })
            .collect_view();
        view!{
            <details class="cr-panel">
                <summary>{if a.draft {"Lihat draf pengguna lain"} else {"Lihat nilai final"}}</summary>
                <dl>{fields}</dl>
            </details>
        }.into_any()
    };
    view! {
        <li id=format!("p{id}") class="assessment">
            <div class="inv-line">
                <strong>{format!("#{} · {}",id,a.device)}</strong>
                <span class="inv-state" class:draft=a.draft>{status}</span>
            </div>
            <p>{format!("{} · {} · Versi {}",a.location,a.date,a.version)}</p>
            {(!a.reference.is_empty()).then(||view!{<p>{a.reference}</p>})}
            {(saved && a.owned).then(|| view! {
                <p role="status"><strong>{if a.draft {"Draf tersimpan."} else {"Penilaian berhasil difinalkan."}}</strong></p>
            })}
            {content}
        </li>
    }
}

#[derive(Deserialize)]
struct Notice {
    tersimpan: Option<i64>,
}

async fn index(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Query(notice): Query<Notice>,
) -> Result<Response, AuthError> {
    let user = match user {
        Ok(user) => user,
        Err(err) => return Ok(page_error(err)),
    };
    if let Err(err) = user.require(Access::WriteAssessments) {
        return Ok(page_error(err));
    }
    let devices = sqlx::query_as::<_, (i64, String, String, String)>(
        "SELECT d.id,d.kode,d.nama,l.nama FROM perangkat d JOIN lokasi l ON l.id=d.lokasi_id
         WHERE d.status='aktif' ORDER BY d.kode",
    )
    .fetch_all(&pool)
    .await?;
    let version = sqlx::query_as::<_, (i64, i32, String, String)>(
        "SELECT id,nomor,nama,to_char(now() AT TIME ZONE 'Asia/Jakarta','YYYY-MM-DD')
         FROM versi_kriteria WHERE status='aktif'",
    )
    .fetch_optional(&pool)
    .await?;
    let mut conn = pool.acquire().await?;
    let list = load(&mut conn, &user, None).await?;
    let empty = list.is_empty();
    let rows = list
        .into_iter()
        .map(|a| {
            let saved = notice.tersimpan == Some(a.id);
            entry(a, saved)
        })
        .collect_view();
    let creation = match version {
        None => view! {
            <p role="status">"Belum ada versi kriteria aktif. Hubungi Admin untuk mengaktifkannya."</p>
        }.into_any(),
        Some(_) if devices.is_empty() => view! {
            <p role="status">"Belum ada perangkat aktif. "<a href="/lokasi-perangkat">"Buka inventaris"</a></p>
        }.into_any(),
        Some((version, number, name, today)) => {
            let choices = devices.into_iter().map(|(id, code, device, room)| view! {
                <option value=id.to_string()>{format!("{code} · {device} · {room}")}</option>
            }).collect_view();
            view!{
                <form class="access-form assessment-form" method="post" action="/penilaian">
                    <label for="perangkat">"Perangkat"</label>
                    <select id="perangkat" name="perangkat_id" required>
                        <option value="">"Pilih perangkat"</option>{choices}
                    </select>
                    <input type="hidden" name="versi_id" value=version.to_string()/>
                    <p>{format!("Versi aktif {number} · {name}")}</p>
                    <label for="tanggal">"Tanggal pemeriksaan"</label>
                    <input type="date" id="tanggal" name="tanggal_pemeriksaan" value=today required/>
                    <label for="referensi">"Referensi pemeriksaan (opsional)"</label>
                    <input id="referensi" name="referensi" maxlength="200"/>
                    <button type="submit">{icon("plus")}"Buat draf"</button>
                </form>
            }.into_any()
        }
    };
    Ok(workspace(
        &user,
        "/penilaian",
        "Penilaian",
        StatusCode::OK,
        view! {
            <div class="heading"><div><h1>"Penilaian"</h1>
                <p>"Catat kondisi perangkat dan periksa setiap nilai sebelum finalisasi."</p></div></div>
            <div class="split-content">
                <section><h2>"Penilaian baru"</h2>{creation}</section>
                <section><h2>"Daftar penilaian"</h2>
                    {empty.then(||view!{<p role="status">"Belum ada penilaian."</p>})}
                    <ul class="access-list">{rows}</ul>
                </section>
            </div>
        },
    ))
}
