use std::collections::HashMap;

use axum::{
    Extension, Form, Router,
    extract::{Path, Query},
    http::{StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::{PgPool, Row};

use super::auth::{Access, AuthError, SameOrigin, SessionUser};

#[derive(Deserialize)]
pub struct LocationForm {
    kode: String,
    nama: String,
    tipe: String,
}

#[derive(Deserialize)]
pub struct DeviceForm {
    kode: String,
    nama: String,
    lokasi_id: i64,
}

#[derive(Deserialize)]
pub struct VersionForm {
    nama: String,
}

#[derive(Deserialize)]
pub struct AssessmentForm {
    perangkat_id: i64,
    versi_id: i64,
    referensi: Option<String>,
}

pub async fn seed_demo(pool: &PgPool) -> Result<(), AuthError> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO lokasi(kode,nama,tipe) VALUES
         ('LAB-UJI','Lab Sintetis UAT','lab'),
         ('KELAS-UJI','Ruang Kelas Sintetis UAT','kelas')
         ON CONFLICT(kode) DO UPDATE SET nama=EXCLUDED.nama,aktif=true",
    )
    .execute(&mut *tx)
    .await?;

    for (kode, nama, lokasi_kode) in [
        ("PC-UJI-001", "Komputer uji satu", "LAB-UJI"),
        ("PC-UJI-002", "Komputer uji dua", "KELAS-UJI"),
    ] {
        sqlx::query(
            "INSERT INTO perangkat(kode,nama,lokasi_id)
             SELECT $1,$2,id FROM lokasi WHERE kode=$3
             ON CONFLICT(kode) DO UPDATE SET nama=EXCLUDED.nama,status='aktif'",
        )
        .bind(kode)
        .bind(nama)
        .bind(lokasi_kode)
        .execute(&mut *tx)
        .await?;
    }

    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM pengguna WHERE username='demo-admin'")
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AuthError::Invalid("Buat akun demo terlebih dahulu."))?;
    let evaluator_id: i64 =
        sqlx::query_scalar("SELECT id FROM pengguna WHERE username='demo-penilai'")
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(admin_id);
    let version_id: i64 = sqlx::query_scalar(
        "INSERT INTO versi_kriteria(nama,nomor,status,dibuat_oleh)
         VALUES('UJI SINTESIS: Versi Alda',9001,'aktif',$1)
         ON CONFLICT(nomor) DO UPDATE SET nama=EXCLUDED.nama,status='aktif'
         RETURNING id",
    )
    .bind(admin_id)
    .fetch_one(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE versi_kriteria SET status='nonaktif',diubah_pada=now()
                 WHERE status='aktif' AND id<>$1",
    )
    .bind(version_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE versi_kriteria SET status='aktif',diubah_pada=now() WHERE id=$1")
        .bind(version_id)
        .execute(&mut *tx)
        .await?;

    for (code, name, kind, weight, order) in [
        (
            "UJI-KERUSAKAN",
            "Kerusakan uji sintesis",
            "cost",
            3i32,
            1i32,
        ),
        ("UJI-USIA", "Usia uji sintesis", "cost", 2i32, 2i32),
        ("UJI-DAMPAK", "Dampak uji sintesis", "benefit", 3i32, 3i32),
    ] {
        let criterion_id: i64 = sqlx::query_scalar(
            "INSERT INTO kriteria(kode,nama) VALUES($1,$2)
             ON CONFLICT(kode) DO UPDATE SET nama=EXCLUDED.nama RETURNING id",
        )
        .bind(code)
        .bind(name)
        .fetch_one(&mut *tx)
        .await?;
        let config_id: i64 = sqlx::query_scalar(
            "INSERT INTO konfigurasi_kriteria(versi_id,kriteria_id,nama_tampil,jenis,bobot,urutan)
             VALUES($1,$2,$3,$4,$5,$6)
             ON CONFLICT(versi_id,kriteria_id) DO UPDATE SET nama_tampil=EXCLUDED.nama_tampil,
                jenis=EXCLUDED.jenis,bobot=EXCLUDED.bobot,urutan=EXCLUDED.urutan
             RETURNING id",
        )
        .bind(version_id)
        .bind(criterion_id)
        .bind(name)
        .bind(kind)
        .bind(weight)
        .bind(order)
        .fetch_one(&mut *tx)
        .await?;
        for (scale_code, label, value) in [
            ("1", "Sangat rendah", 1i32),
            ("2", "Rendah", 2i32),
            ("3", "Sedang", 3i32),
            ("4", "Tinggi", 4i32),
            ("5", "Sangat tinggi", 5i32),
        ] {
            sqlx::query(
                "INSERT INTO skala_penilaian(konfigurasi_id,kode,label,nilai_numerik)
                 VALUES($1,$2,$3,$4)
                 ON CONFLICT(konfigurasi_id,kode) DO UPDATE SET label=EXCLUDED.label,nilai_numerik=EXCLUDED.nilai_numerik"
            ).bind(config_id).bind(scale_code).bind(label).bind(value).execute(&mut *tx).await?;
        }
    }

    let devices = [
        ("PC-UJI-001", ["1", "2", "4"]),
        ("PC-UJI-002", ["3", "2", "5"]),
    ];
    for (device_code, selected) in devices {
        let device_id: i64 = sqlx::query_scalar("SELECT id FROM perangkat WHERE kode=$1")
            .bind(device_code)
            .fetch_one(&mut *tx)
            .await?;
        let assessment_id: i64 = sqlx::query_scalar(
            "INSERT INTO penilaian(perangkat_id,versi_id,pengguna_id,status,referensi)
             SELECT $1,$2,$3,'final','UAT sintetis Alda'
             WHERE NOT EXISTS (
                 SELECT 1 FROM penilaian WHERE perangkat_id=$1 AND versi_id=$2 AND status='final'
             )
             RETURNING id",
        )
        .bind(device_id)
        .bind(version_id)
        .bind(evaluator_id)
        .fetch_optional(&mut *tx)
        .await?
        .unwrap_or_else(|| 0);
        if assessment_id != 0 {
            for (index, scale_code) in selected.into_iter().enumerate() {
                let config_id: i64 = sqlx::query_scalar(
                    "SELECT id FROM konfigurasi_kriteria WHERE versi_id=$1 ORDER BY urutan LIMIT 1 OFFSET $2"
                ).bind(version_id).bind(index as i64).fetch_one(&mut *tx).await?;
                let scale_id: i64 = sqlx::query_scalar(
                    "SELECT id FROM skala_penilaian WHERE konfigurasi_id=$1 AND kode=$2",
                )
                .bind(config_id)
                .bind(scale_code)
                .fetch_one(&mut *tx)
                .await?;
                sqlx::query(
                    "INSERT INTO nilai_penilaian(penilaian_id,konfigurasi_id,skala_id)
                     VALUES($1,$2,$3)",
                )
                .bind(assessment_id)
                .bind(config_id)
                .bind(scale_id)
                .execute(&mut *tx)
                .await?;
            }
        }
    }
    tx.commit().await?;
    Ok(())
}

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/lokasi-perangkat", get(inventory_page))
        .route("/lokasi-perangkat/lokasi", post(create_location))
        .route("/lokasi-perangkat/perangkat", post(create_device))
        .route(
            "/lokasi-perangkat/perangkat/{id}/arsip",
            post(archive_device),
        )
        .route("/kriteria", get(criteria_page))
        .route("/kriteria", post(create_version))
        .route("/kriteria/{id}/aktifkan", post(activate_version))
        .route("/penilaian", get(assessment_page))
        .route("/penilaian", post(create_assessment))
        .route("/penilaian/{id}", post(save_assessment))
        .route("/penilaian/{id}/final", post(finalize_assessment))
}

fn page(title: &str, status: StatusCode, content: impl IntoView) -> Response {
    let html = view! {
        <html lang="id">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <title>{format!("{title} | SPK Lab TIK")}</title>
                <link rel="stylesheet" href="/pkg/spk-lab-tik.css"/>
            </head>
            <body><main class="access-page">{content}</main></body>
        </html>
    }
    .to_html();
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Html(format!("<!doctype html>{html}")),
    )
        .into_response()
}

fn auth_error(error: AuthError) -> Response {
    if matches!(error, AuthError::Unauthenticated) {
        return Redirect::to("/masuk").into_response();
    }
    page(
        "Akses ditolak",
        error.status(),
        view! {
            <h1>"Akses ditolak"</h1><p role="alert">{error.to_string()}</p>
            <p><a href="/dasbor">"Kembali ke dasbor"</a></p>
        },
    )
}

fn normalized_code(value: &str) -> Result<String, AuthError> {
    let value = value.trim().to_ascii_uppercase();
    if (2..=32).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        Ok(value)
    } else {
        Err(AuthError::Invalid(
            "Kode harus 2–32 karakter berupa huruf, angka, tanda hubung, atau garis bawah.",
        ))
    }
}

async fn inventory_page(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let user = match user {
        Ok(u) => u,
        Err(e) => return auth_error(e),
    };
    if let Err(e) = user.require(Access::ManageDevices) {
        return auth_error(e);
    }
    let kode = query.get("kode").map(|v| v.trim()).unwrap_or("");
    let lokasi = query.get("lokasi").and_then(|v| v.parse::<i64>().ok());
    let mut sql = "SELECT d.id, d.kode, d.nama, d.status, l.nama AS lokasi_nama
                   FROM perangkat d JOIN lokasi l ON l.id=d.lokasi_id WHERE true"
        .to_string();
    if !kode.is_empty() {
        sql.push_str(" AND d.kode ILIKE '%' || $1 || '%'");
    }
    if lokasi.is_some() {
        sql.push_str(if kode.is_empty() {
            " AND d.lokasi_id=$1"
        } else {
            " AND d.lokasi_id=$2"
        });
    }
    sql.push_str(" ORDER BY d.kode");
    let mut q = sqlx::query(&sql);
    if !kode.is_empty() {
        q = q.bind(kode.to_ascii_uppercase());
    }
    if let Some(lokasi) = lokasi {
        q = q.bind(lokasi);
    }
    let rows = match q.fetch_all(&pool).await {
        Ok(r) => r,
        Err(_) => return auth_error(AuthError::Internal),
    };
    let locations = match sqlx::query("SELECT id,nama FROM lokasi WHERE aktif ORDER BY nama")
        .fetch_all(&pool)
        .await
    {
        Ok(r) => r,
        Err(_) => return auth_error(AuthError::Internal),
    };
    let device_items = rows.iter().map(|r| view! {
        <li><strong>{r.try_get::<String,_>("kode").unwrap_or_default()}</strong>" · "
            {r.try_get::<String,_>("lokasi_nama").unwrap_or_default()} " · "
            {r.try_get::<String,_>("nama").unwrap_or_default()} " · "
            <span>{r.try_get::<String,_>("status").unwrap_or_default()}</span>
            {if r.try_get::<String,_>("status").unwrap_or_default()=="aktif" {
                view! { <form method="post" action=format!("/lokasi-perangkat/perangkat/{}/arsip", r.try_get::<i64,_>("id").unwrap_or_default())>
                    <button type="submit" class="access-secondary">"Arsipkan"</button></form> }.into_any()
            } else { view! { <span></span> }.into_any() }}
        </li>
    }).collect_view();
    page(
        "Lokasi dan perangkat",
        StatusCode::OK,
        view! {
            <p class="access-nav"><a href="/dasbor">"Kembali ke dasbor"</a></p>
            <h1>"Lokasi dan perangkat"</h1>
            <form class="access-form" method="get" action="/lokasi-perangkat">
                <label for="kode">"Cari kode"</label><input id="kode" name="kode" value=kode/>
                <label for="lokasi">"Lokasi"</label><select id="lokasi" name="lokasi">
                    <option value="">"Semua lokasi"</option>
                    {locations.iter().map(|l| view! { <option value=l.try_get::<i64,_>("id").unwrap_or_default().to_string()>{l.try_get::<String,_>("nama").unwrap_or_default()}</option> }).collect_view()}
                </select><button type="submit">"Cari"</button>
            </form>
            <h2>"Inventaris"</h2>
            {if rows.is_empty() { view! { <p role="status">"Inventaris kosong atau filter tidak menemukan perangkat."</p> }.into_any() } else { view! { <ul class="access-list">{device_items}</ul> }.into_any() }}
            {if user.require(Access::ManageConfiguration).is_ok() { view! {
                <h2>"Tambah lokasi"</h2>
                <form class="access-form" method="post" action="/lokasi-perangkat/lokasi">
                    <label for="lkode">"Kode lokasi"</label><input id="lkode" name="kode" required maxlength="32"/>
                    <label for="lnama">"Nama lokasi"</label><input id="lnama" name="nama" required maxlength="100"/>
                    <label for="tipe">"Jenis"</label><select id="tipe" name="tipe"><option value="lab">"Lab"</option><option value="kelas">"Ruang kelas"</option></select>
                    <button type="submit">"Tambah lokasi"</button>
                </form>
                <h2>"Tambah perangkat"</h2>
                <form class="access-form" method="post" action="/lokasi-perangkat/perangkat">
                    <label for="dkode">"Kode inventaris"</label><input id="dkode" name="kode" required maxlength="32"/>
                    <label for="dnama">"Nama perangkat"</label><input id="dnama" name="nama" required maxlength="100"/>
                    <label for="dloc">"Lokasi"</label><select id="dloc" name="lokasi_id">{locations.iter().map(|l| view! { <option value=l.try_get::<i64,_>("id").unwrap_or_default().to_string()>{l.try_get::<String,_>("nama").unwrap_or_default()}</option> }).collect_view()}</select>
                    <button type="submit">"Tambah perangkat"</button>
                </form>
            }.into_any() } else { view! { <span></span> }.into_any() }}
        },
    )
}

async fn create_location(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<LocationForm>,
) -> Response {
    if let Err(e) = user.require(Access::ManageConfiguration) {
        return e.into_response();
    }
    let kode = match normalized_code(&form.kode) {
        Ok(v) => v,
        Err(e) => return e.into_response(),
    };
    let tipe = if form.tipe == "lab" || form.tipe == "kelas" {
        form.tipe
    } else {
        return AuthError::Invalid("Jenis lokasi tidak sah.").into_response();
    };
    match sqlx::query("INSERT INTO lokasi(kode,nama,tipe) VALUES($1,$2,$3)")
        .bind(kode)
        .bind(form.nama.trim())
        .bind(tipe)
        .execute(&pool)
        .await
    {
        Ok(_) => Redirect::to("/lokasi-perangkat").into_response(),
        Err(e) if matches!(e, sqlx::Error::Database(ref d) if d.is_unique_violation()) => {
            AuthError::Conflict("Kode lokasi sudah digunakan.").into_response()
        }
        Err(_) => AuthError::Internal.into_response(),
    }
}

async fn create_device(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<DeviceForm>,
) -> Response {
    if let Err(e) = user.require(Access::ManageDevices) {
        return e.into_response();
    }
    let kode = match normalized_code(&form.kode) {
        Ok(v) => v,
        Err(e) => return e.into_response(),
    };
    match sqlx::query("INSERT INTO perangkat(kode,nama,lokasi_id) VALUES($1,$2,$3)")
        .bind(kode)
        .bind(form.nama.trim())
        .bind(form.lokasi_id)
        .execute(&pool)
        .await
    {
        Ok(_) => Redirect::to("/lokasi-perangkat").into_response(),
        Err(e) if matches!(e, sqlx::Error::Database(ref d) if d.is_unique_violation()) => {
            AuthError::Conflict("Kode inventaris sudah digunakan.").into_response()
        }
        Err(_) => AuthError::Internal.into_response(),
    }
}

async fn archive_device(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Response {
    if let Err(e) = user.require(Access::ManageDevices) {
        return e.into_response();
    }
    match sqlx::query("UPDATE perangkat SET status='arsip',diubah_pada=now() WHERE id=$1")
        .bind(id)
        .execute(&pool)
        .await
    {
        Ok(r) if r.rows_affected() == 1 => Redirect::to("/lokasi-perangkat").into_response(),
        _ => AuthError::NotFound.into_response(),
    }
}

async fn criteria_page(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
) -> Response {
    let user = match user {
        Ok(u) => u,
        Err(e) => return auth_error(e),
    };
    if let Err(e) = user.require(Access::ReadConfiguration) {
        return auth_error(e);
    }
    let can_manage = user.require(Access::ManageConfiguration).is_ok();
    let versions =
        match sqlx::query("SELECT id,nama,nomor,status FROM versi_kriteria ORDER BY nomor DESC")
            .fetch_all(&pool)
            .await
        {
            Ok(r) => r,
            Err(_) => return auth_error(AuthError::Internal),
        };
    let items = versions.iter().map(|v| {
        let id=v.try_get::<i64,_>("id").unwrap_or_default();
        let status=v.try_get::<String,_>("status").unwrap_or_default();
        view! {
            <li>
                <strong>{v.try_get::<String,_>("nama").unwrap_or_default()}</strong>
                " · Versi " {v.try_get::<i32,_>("nomor").unwrap_or_default()} " · " {status.clone()}
                {if can_manage && status=="draft" { view! {
                    <form method="post" action=format!("/kriteria/{id}/aktifkan")>
                        <button type="submit">"Aktifkan versi"</button>
                    </form>
                }.into_any() } else { view! { <span></span> }.into_any() }}
            </li>
        }
    }).collect_view();
    page(
        "Kriteria dan skala",
        StatusCode::OK,
        view! {
            <p class="access-nav"><a href="/dasbor">"Kembali ke dasbor"</a></p>
            <h1>"Versi kriteria dan skala"</h1>
            {if versions.is_empty() { view! { <p role="status">"Belum ada versi kriteria."</p> }.into_any() } else { view! { <ul class="access-list">{items}</ul> }.into_any() }}
            {if can_manage { view! {
                <h2>"Buat draf versi uji sintesis"</h2>
                <p>"Contoh sintetis berlabel; bobot dan kategori lapangan belum ditetapkan."</p>
                <form class="access-form" method="post" action="/kriteria">
                    <label for="vnama">"Nama versi"</label>
                    <input id="vnama" name="nama" maxlength="100" required/>
                    <button type="submit">"Buat draf"</button>
                </form>
            }.into_any() } else { view! { <span></span> }.into_any() }}
        },
    )
}

async fn create_version(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<VersionForm>,
) -> Response {
    if let Err(e) = user.require(Access::ManageConfiguration) {
        return e.into_response();
    }
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => return AuthError::Internal.into_response(),
    };
    let nomor: i32 = match sqlx::query_scalar("SELECT COALESCE(MAX(nomor),0)+1 FROM versi_kriteria")
        .fetch_one(&mut *tx)
        .await
    {
        Ok(v) => v,
        Err(_) => return AuthError::Internal.into_response(),
    };
    let version_id: i64 = match sqlx::query_scalar(
        "INSERT INTO versi_kriteria(nama,nomor,dibuat_oleh) VALUES($1,$2,$3) RETURNING id",
    )
    .bind(form.nama.trim())
    .bind(nomor)
    .bind(user.id)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(v) => v,
        Err(_) => return AuthError::Internal.into_response(),
    };
    let synthetic = [
        ("KERUSAKAN", "Kerusakan perangkat", "cost", 3i32, 1i32),
        ("USIA", "Usia perangkat", "cost", 2i32, 2i32),
        ("DAMPAK", "Dampak operasi", "benefit", 3i32, 3i32),
    ];
    for (code, name, kind, weight, order) in synthetic {
        let criteria_id: i64 = match sqlx::query_scalar(
            "INSERT INTO kriteria(kode,nama) VALUES($1,$2)
             ON CONFLICT(kode) DO UPDATE SET nama=EXCLUDED.nama RETURNING id",
        )
        .bind(code)
        .bind(name)
        .fetch_one(&mut *tx)
        .await
        {
            Ok(v) => v,
            Err(_) => return AuthError::Internal.into_response(),
        };
        let config_id: i64 = match sqlx::query_scalar(
            "INSERT INTO konfigurasi_kriteria(versi_id,kriteria_id,nama_tampil,jenis,bobot,urutan)
             VALUES($1,$2,$3,$4,$5,$6) RETURNING id",
        )
        .bind(version_id)
        .bind(criteria_id)
        .bind(name)
        .bind(kind)
        .bind(weight)
        .bind(order)
        .fetch_one(&mut *tx)
        .await
        {
            Ok(v) => v,
            Err(_) => return AuthError::Internal.into_response(),
        };
        for (scale_code, label, value) in [
            ("1", "Tidak ada / sangat rendah", 1i32),
            ("2", "Rendah", 2i32),
            ("3", "Sedang", 3i32),
            ("4", "Tinggi", 4i32),
            ("5", "Sangat tinggi", 5i32),
        ] {
            if sqlx::query("INSERT INTO skala_penilaian(konfigurasi_id,kode,label,nilai_numerik) VALUES($1,$2,$3,$4)")
                .bind(config_id).bind(scale_code).bind(label).bind(value).execute(&mut *tx).await.is_err() {
                return AuthError::Internal.into_response();
            }
        }
    }
    if tx.commit().await.is_err() {
        return AuthError::Internal.into_response();
    }
    Redirect::to("/kriteria").into_response()
}

async fn activate_version(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Response {
    if let Err(e) = user.require(Access::ManageConfiguration) {
        return e.into_response();
    }
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => return AuthError::Internal.into_response(),
    };
    let invalid: bool = sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM konfigurasi_kriteria c
            LEFT JOIN skala_penilaian s ON s.konfigurasi_id=c.id
            WHERE c.versi_id=$1
            GROUP BY c.id
            HAVING c.bobot <= 0 OR COUNT(s.id)<2
        )",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await
    .unwrap_or(Some(true))
    .unwrap_or(false);
    if invalid {
        return AuthError::Invalid("Versi memiliki bobot atau skala tidak valid.").into_response();
    }
    let draft: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM versi_kriteria WHERE id=$1 AND status='draft')",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .unwrap_or(false);
    if !draft {
        return AuthError::Conflict("Hanya draf yang dapat diaktifkan.").into_response();
    }
    if sqlx::query(
        "UPDATE versi_kriteria SET status='nonaktif',diubah_pada=now() WHERE status='aktif'",
    )
    .execute(&mut *tx)
    .await
    .is_err()
        || sqlx::query("UPDATE versi_kriteria SET status='aktif',diubah_pada=now() WHERE id=$1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .is_err()
    {
        return AuthError::Internal.into_response();
    }
    if tx.commit().await.is_err() {
        AuthError::Internal.into_response()
    } else {
        Redirect::to("/kriteria").into_response()
    }
}

async fn assessment_page(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
) -> Response {
    let user = match user {
        Ok(u) => u,
        Err(e) => return auth_error(e),
    };
    if let Err(e) = user.require(Access::WriteAssessments) {
        return auth_error(e);
    }
    let devices =
        match sqlx::query("SELECT id,kode,nama FROM perangkat WHERE status='aktif' ORDER BY kode")
            .fetch_all(&pool)
            .await
        {
            Ok(r) => r,
            Err(_) => return auth_error(AuthError::Internal),
        };
    let versions = match sqlx::query(
        "SELECT id,nama,nomor FROM versi_kriteria WHERE status='aktif' ORDER BY nomor DESC",
    )
    .fetch_all(&pool)
    .await
    {
        Ok(r) => r,
        Err(_) => return auth_error(AuthError::Internal),
    };
    let assessments = match sqlx::query(
        "SELECT p.id,p.status,p.tanggal_pemeriksaan,p.referensi,p.versi_id,d.kode,d.nama,v.nomor
         FROM penilaian p JOIN perangkat d ON d.id=p.perangkat_id
         JOIN versi_kriteria v ON v.id=p.versi_id
         WHERE p.pengguna_id=$1 OR $2='admin'
         ORDER BY p.dibuat_pada DESC",
    )
    .bind(user.id)
    .bind(user.role.code())
    .fetch_all(&pool)
    .await
    {
        Ok(r) => r,
        Err(_) => return auth_error(AuthError::Internal),
    };
    let config_rows = match sqlx::query(
        "SELECT c.id,c.versi_id,c.nama_tampil,c.urutan,c.jenis,s.id AS skala_id,s.kode,s.label
         FROM konfigurasi_kriteria c
         JOIN skala_penilaian s ON s.konfigurasi_id=c.id
         ORDER BY c.versi_id,c.urutan,s.id",
    )
    .fetch_all(&pool)
    .await
    {
        Ok(r) => r,
        Err(_) => return auth_error(AuthError::Internal),
    };
    let list = assessments.iter().map(|r| {
        let id=r.try_get::<i64,_>("id").unwrap_or_default();
        let status=r.try_get::<String,_>("status").unwrap_or_default();
        let version=r.try_get::<i64,_>("versi_id").unwrap_or_default();
        let configs = config_rows.iter().filter(|c| c.try_get::<i64,_>("versi_id").unwrap_or_default()==version);
        let mut seen=std::collections::HashSet::new();
        let forms=configs.filter_map(|c| {
            let cid=c.try_get::<i64,_>("id").unwrap_or_default();
            if !seen.insert(cid) { return None; }
            let name=c.try_get::<String,_>("nama_tampil").unwrap_or_default();
            let kind=c.try_get::<String,_>("jenis").unwrap_or_default();
            let options=config_rows.iter().filter(|s| s.try_get::<i64,_>("versi_id").unwrap_or_default()==version && s.try_get::<i64,_>("id").unwrap_or_default()==cid).map(|s| view! {
                <option value=s.try_get::<i64,_>("skala_id").unwrap_or_default().to_string()>{s.try_get::<String,_>("kode").unwrap_or_default()}" - "{s.try_get::<String,_>("label").unwrap_or_default()}</option>
            }).collect_view();
            Some(view! { <label>{name}" ("{kind}")"</label><select name=format!("c-{cid}")><option value="">"Belum dipilih"</option>{options}</select> })
        }).collect_view();
        view! {
            <li id=format!("p{id}")>
                <strong>{r.try_get::<String,_>("kode").unwrap_or_default()}</strong>" · "
                {r.try_get::<String,_>("nama").unwrap_or_default()} " · Versi "
                {r.try_get::<i32,_>("nomor").unwrap_or_default()} " · "
                {status.clone()}
                {if status=="draft" { view! {
                    <form class="access-form" method="post" action=format!("/penilaian/{id}")>
                        {forms}
                        <button type="submit">"Simpan draf"</button>
                    </form>
                    <form method="post" action=format!("/penilaian/{id}/final")>
                        <button type="submit">"Finalisasi"</button>
                    </form>
                }.into_any() } else { view! { <span></span> }.into_any() }}
            </li>
        }
    }).collect_view();
    page(
        "Penilaian",
        StatusCode::OK,
        view! {
            <p class="access-nav"><a href="/dasbor">"Kembali ke dasbor"</a></p>
            <h1>"Draf dan penilaian final"</h1>
            <form class="access-form" method="post" action="/penilaian">
                <label for="perangkat">"Perangkat"</label><select id="perangkat" name="perangkat_id">{devices.iter().map(|d| view! { <option value=d.try_get::<i64,_>("id").unwrap_or_default().to_string()>{d.try_get::<String,_>("kode").unwrap_or_default()}" · "{d.try_get::<String,_>("nama").unwrap_or_default()}</option> }).collect_view()}</select>
                <label for="versi">"Versi kriteria aktif"</label><select id="versi" name="versi_id">{versions.iter().map(|v| view! { <option value=v.try_get::<i64,_>("id").unwrap_or_default().to_string()>"Versi "{v.try_get::<i32,_>("nomor").unwrap_or_default()}</option> }).collect_view()}</select>
                <label for="referensi">"Referensi pemeriksaan"</label><input id="referensi" name="referensi" maxlength="200"/>
                <button type="submit">"Buat draf"</button>
            </form>
            <h2>"Daftar penilaian"</h2>
            {if assessments.is_empty() { view! { <p role="status">"Belum ada penilaian."</p> }.into_any() } else { view! { <ul class="access-list">{list}</ul> }.into_any() }}
        },
    )
}

async fn create_assessment(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(form): Form<AssessmentForm>,
) -> Response {
    if let Err(e) = user.require(Access::WriteAssessments) {
        return e.into_response();
    }
    let active: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM versi_kriteria WHERE id=$1 AND status='aktif')",
    )
    .bind(form.versi_id)
    .fetch_one(&pool)
    .await
    .unwrap_or(false);
    if !active {
        return AuthError::Invalid("Pilih versi kriteria aktif.").into_response();
    }
    match sqlx::query(
        "INSERT INTO penilaian(perangkat_id,versi_id,pengguna_id,referensi)
         VALUES($1,$2,$3,$4)",
    )
    .bind(form.perangkat_id)
    .bind(form.versi_id)
    .bind(user.id)
    .bind(form.referensi.unwrap_or_default().trim())
    .execute(&pool)
    .await
    {
        Ok(_) => Redirect::to("/penilaian").into_response(),
        Err(_) => AuthError::Internal.into_response(),
    }
}

async fn save_assessment(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(values): Form<HashMap<String, String>>,
) -> Response {
    if let Err(e) = user.require(Access::WriteAssessments) {
        return e.into_response();
    }
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => return AuthError::Internal.into_response(),
    };
    let row = sqlx::query("SELECT status,pengguna_id,versi_id FROM penilaian WHERE id=$1")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .unwrap_or(None);
    let Some(row) = row else {
        return AuthError::NotFound.into_response();
    };
    if row.try_get::<String, _>("status").unwrap_or_default() == "final"
        || (row.try_get::<i64, _>("pengguna_id").unwrap_or_default() != user.id)
    {
        return AuthError::Forbidden.into_response();
    }
    let version = row.try_get::<i64, _>("versi_id").unwrap_or_default();
    for (key, scale_text) in values {
        if let Some(config_text) = key.strip_prefix("c-") {
            if let (Ok(config), Ok(scale)) = (config_text.parse::<i64>(), scale_text.parse::<i64>())
            {
                let valid: bool=sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM skala_penilaian s JOIN konfigurasi_kriteria c ON c.id=s.konfigurasi_id
                     WHERE c.versi_id=$1 AND c.id=$2 AND s.id=$3)"
                ).bind(version).bind(config).bind(scale).fetch_one(&mut *tx).await.unwrap_or(false);
                if !valid {
                    return AuthError::Invalid(
                        "Nilai dipilih dari versi atau kriteria yang tidak sesuai.",
                    )
                    .into_response();
                }
                if sqlx::query(
                    "INSERT INTO nilai_penilaian(penilaian_id,konfigurasi_id,skala_id) VALUES($1,$2,$3)
                     ON CONFLICT(penilaian_id,konfigurasi_id) DO UPDATE SET skala_id=EXCLUDED.skala_id"
                ).bind(id).bind(config).bind(scale).execute(&mut *tx).await.is_err() {
                    return AuthError::Internal.into_response();
                }
            }
        }
    }
    let _ = sqlx::query("UPDATE penilaian SET diubah_pada=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await;
    if tx.commit().await.is_err() {
        AuthError::Internal.into_response()
    } else {
        Redirect::to("/penilaian").into_response()
    }
}

async fn finalize_assessment(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Response {
    if let Err(e) = user.require(Access::WriteAssessments) {
        return e.into_response();
    }
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => return AuthError::Internal.into_response(),
    };
    let row = sqlx::query("SELECT status,pengguna_id,versi_id FROM penilaian WHERE id=$1")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await
        .unwrap_or(None);
    let Some(row) = row else {
        return AuthError::NotFound.into_response();
    };
    if row.try_get::<String, _>("status").unwrap_or_default() == "final" {
        return Redirect::to("/penilaian").into_response();
    }
    if row.try_get::<i64, _>("pengguna_id").unwrap_or_default() != user.id {
        return AuthError::Forbidden.into_response();
    }
    let version = row.try_get::<i64, _>("versi_id").unwrap_or_default();
    let counts: (i64,i64)=sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM konfigurasi_kriteria WHERE versi_id=$1),
                (SELECT COUNT(*) FROM nilai_penilaian n JOIN konfigurasi_kriteria c ON c.id=n.konfigurasi_id
                 WHERE n.penilaian_id=$2 AND c.versi_id=$1)"
    ).bind(version).bind(id).fetch_one(&mut *tx).await.unwrap_or((0,0));
    if counts.0 == 0 || counts.0 != counts.1 {
        return AuthError::Invalid("Finalisasi ditolak: semua kriteria wajib dilengkapi.")
            .into_response();
    }
    if sqlx::query(
        "UPDATE penilaian SET status='final',diubah_pada=now() WHERE id=$1 AND status='draft'",
    )
    .bind(id)
    .execute(&mut *tx)
    .await
    .is_err()
    {
        return AuthError::Internal.into_response();
    }
    if tx.commit().await.is_err() {
        AuthError::Internal.into_response()
    } else {
        Redirect::to("/penilaian").into_response()
    }
}
