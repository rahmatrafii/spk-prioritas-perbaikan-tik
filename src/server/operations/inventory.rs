use crate::{icons::icon, server::ui::workspace};
use std::collections::HashMap;

use axum::{
    Extension, Form, Router,
    extract::{Path, Query},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::PgPool;

use crate::server::auth::{Access, AuthError, SameOrigin, SessionUser, page_error, protected_page};

pub(super) fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/lokasi-perangkat", get(inventory))
        .route("/lokasi-perangkat/{kind}", get(editor).post(save))
        .route("/lokasi-perangkat/{kind}/{id}", get(editor).post(save))
        .route("/lokasi-perangkat/perangkat/{id}/riwayat", get(history))
        .route("/lokasi-perangkat/perangkat/{id}/arsip", post(archive))
}

const ROOT: &str = "/lokasi-perangkat";

type Location = (i64, String, String, String);
type DeviceRow = (
    i64,
    String,
    String,
    Option<String>,
    String,
    String,
    String,
    Option<String>,
);

async fn locations(pool: &PgPool) -> Result<Vec<Location>, sqlx::Error> {
    sqlx::query_as("SELECT id,kode,nama,tipe FROM lokasi WHERE aktif ORDER BY nama,kode")
        .fetch_all(pool)
        .await
}

fn location_label(loc: &Location) -> String {
    let kind = if loc.3 == "lab" { "Lab" } else { "Ruang kelas" };
    format!("{} · {} ({kind})", loc.1, loc.2)
}

fn options(locations: &[Location], selected: Option<i64>) -> impl IntoView + use<> {
    locations.iter().map(|loc| view! {
        <option value=loc.0.to_string() selected={selected == Some(loc.0)}>{location_label(loc)}</option>
    }).collect_view()
}

fn message(status: StatusCode, text: &'static str) -> Response {
    protected_page(
        "Inventaris",
        status,
        view! {
            <h1>"Lokasi dan perangkat"</h1>
            <p class="access-error" role="alert">{text}</p>
            <a href=ROOT>{icon("arrow-left")}"Kembali ke inventaris"</a>
        },
    )
}

async fn inventory(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Response, AuthError> {
    let user = match user {
        Ok(user) => user,
        Err(err) => return Ok(page_error(err)),
    };
    if let Err(err) = user.require(Access::ManageDevices) {
        return Ok(page_error(err));
    }
    let admin = user.require(Access::ManageConfiguration).is_ok();
    let code = query.get("kode").map(|s| s.trim()).unwrap_or_default();
    let rooms = locations(&pool).await?;
    let room = match query.get("lokasi").filter(|id| !id.is_empty()) {
        None => None,
        Some(value) => match value.parse::<i64>() {
            Ok(id) if rooms.iter().any(|r| r.0 == id) => Some(id),
            _ => {
                return Ok(message(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "Pilih lokasi yang tersedia.",
                ));
            }
        },
    };
    let devices = sqlx::query_as::<_, DeviceRow>(
        "SELECT d.id,d.kode,d.nama,d.jenis,d.status,l.kode,l.nama,d.catatan_kondisi
         FROM perangkat d JOIN lokasi l ON l.id=d.lokasi_id
         WHERE strpos(upper(d.kode),upper($1)) > 0 AND ($2::bigint IS NULL OR l.id=$2)
         ORDER BY d.kode",
    )
    .bind(code)
    .bind(room)
    .fetch_all(&pool)
    .await?;
    let count = devices.len();
    let items = devices.into_iter().map(|(id,code,name,kind,status,room_code,room_name,condition_note)| {
        let active = status == "aktif";
        let path = format!("{ROOT}/perangkat/{id}");
        let edit_label = format!("Ubah perangkat {code}");
        let history_label = format!("Riwayat {code}");
        let confirmation = format!("Arsipkan {code}? Perangkat tidak bisa dinilai lagi. Riwayatnya tetap tersedia.");
        view! {
            <li>
                <div class="device"><span class="chip-icon">{icon("monitor")}</span>
                    <div>
                        <strong>{code}</strong><p>{name}{kind.map(|s| format!(" · {s}"))}</p>
                        {condition_note.map(|note| view! { <p class="device-condition">{note}</p> })}
                    </div>
                </div>
                <p class="room">{icon("map-pin")}<span>{room_code}" · "{room_name}</span></p>
                <span class="inv-state" class:inv-archived=!active>{if active {"Aktif"} else {"Arsip"}}</span>
                <div class="inv-actions">
                    {active.then(|| view! { <a href=path.clone() aria-label=edit_label>{icon("pencil")}"Ubah"</a> })}
                    <a href=format!("{path}/riwayat") aria-label=history_label>{icon("history")}"Riwayat"</a>
                {active.then(|| view! {
                    <details class="inv-archive">
                        <summary>{icon("archive")}"Arsipkan"</summary>
                        <form method="post" action=format!("{path}/arsip")>
                            <p>{confirmation}</p>
                            <button type="submit" class="access-secondary">{icon("archive")}"Ya, arsipkan"</button>
                        </form>
                    </details>
                })}
                </div>
            </li>
        }
    }).collect_view();
    let room_options = options(&rooms, room);
    let manage = admin.then(|| {
        let list = rooms.iter().map(|loc| view! {
            <li class="inv-line">
                <span>{location_label(loc)}</span>
                <a href=format!("{ROOT}/lokasi/{}",loc.0) aria-label=format!("Ubah lokasi {}",loc.1)>{icon("pencil")}"Ubah"</a>
            </li>
        }).collect_view();
        view! {
            <details class="inv-locations" open=rooms.is_empty()>
                <summary>"Kelola lokasi ("{rooms.len()}")"</summary>
                <a class="access-button access-secondary" href="/lokasi-perangkat/lokasi">{icon("plus")}"Tambah lokasi"</a>
                <ul class="access-list">{list}</ul>
            </details>
        }
    });
    let notice = match query.get("hasil").map(String::as_str) {
        Some("perangkat") => Some("Perangkat berhasil disimpan."),
        Some("lokasi") => Some("Lokasi berhasil disimpan."),
        Some("arsip") => Some("Perangkat diarsipkan. Riwayat tetap tersedia."),
        _ => None,
    };
    Ok(workspace(
        &user,
        ROOT,
        "Lokasi dan perangkat",
        StatusCode::OK,
        view! {
            <div class="heading">
                <div><h1>"Lokasi dan perangkat"</h1><p>"Kelola inventaris dan riwayat pemeriksaan perangkat."</p></div>
                {(!rooms.is_empty()).then(||view!{
                    <a class="access-button" href="/lokasi-perangkat/perangkat">{icon("plus")}"Tambah perangkat"</a>
                })}
            </div>
            {notice.map(|text| view! { <p role="status">{text}</p> })}
            {manage}
            <form class="access-form inv-search" aria-label="Filter inventaris" method="get" action=ROOT>
                <div><label for="kode">"Cari kode"</label>
                    <input id="kode" name="kode" value=code.to_owned() maxlength="32"/>
                </div>
                <div><label for="lokasi">"Lokasi"</label>
                    <select id="lokasi" name="lokasi">
                        <option value="">"Semua lokasi"</option>{room_options}
                    </select>
                </div>
                <button type="submit">{icon("search")}"Cari"</button>
            </form>

            <div class="inv-line inv-heading">
                <h2>"Inventaris ("{count}")"</h2>
                {(!code.is_empty() || room.is_some()).then(||view!{<a class="row-link" href=ROOT>{icon("x")}"Hapus filter"</a>})}
            </div>
            {(count == 0).then(|| view! { <p role="status">{if rooms.is_empty() {
                if admin {"Tambahkan lokasi sebelum mendaftarkan perangkat."} else {"Minta Admin menambahkan lokasi terlebih dahulu."}
            } else if room.is_some() || !code.is_empty() {"Perangkat tidak ditemukan. Coba kode atau lokasi lain."}
            else {"Belum ada perangkat. Pilih Tambah perangkat untuk memulai."}}</p> })}
            <ul class="access-list inv-list">{items}</ul>
        },
    ))
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Lokasi,
    Perangkat,
}

#[derive(Deserialize)]
struct Target {
    kind: Kind,
    id: Option<i64>,
}

impl Target {
    fn access(&self) -> Access {
        match self.kind {
            Kind::Lokasi => Access::ManageConfiguration,
            Kind::Perangkat => Access::ManageDevices,
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Entry {
    kode: String,
    nama: String,
    tipe: String,
    jenis: String,
    lokasi_id: String,
}

async fn editor(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(target): Path<Target>,
) -> Result<Response, AuthError> {
    let user = match user.and_then(|u| u.require(target.access()).map(|()| u)) {
        Ok(u) => u,
        Err(e) => return Ok(page_error(e)),
    };
    let entry = match (&target.kind, target.id) {
        (_, None) => Entry::default(),
        (Kind::Lokasi, Some(id)) => {
            let row = sqlx::query_as::<_, (String, String, String)>(
                "SELECT kode,nama,tipe FROM lokasi WHERE id=$1 AND aktif",
            )
            .bind(id)
            .fetch_optional(&pool)
            .await?;
            let Some((kode, nama, tipe)) = row else {
                return Ok(message(StatusCode::NOT_FOUND, "Lokasi tidak ditemukan."));
            };
            Entry {
                kode,
                nama,
                tipe,
                ..Default::default()
            }
        }
        (Kind::Perangkat, Some(id)) => {
            let row = sqlx::query_as::<_,(String,String,String,String,String)>(
                "SELECT kode,nama,COALESCE(jenis,''),lokasi_id::text,status FROM perangkat WHERE id=$1"
            ).bind(id).fetch_optional(&pool).await?;
            let Some((kode, nama, jenis, lokasi_id, status)) = row else {
                return Ok(message(StatusCode::NOT_FOUND, "Perangkat tidak ditemukan."));
            };
            if status != "aktif" {
                return Ok(message(
                    StatusCode::CONFLICT,
                    "Perangkat yang diarsipkan tidak dapat diubah.",
                ));
            }
            Entry {
                kode,
                nama,
                jenis,
                lokasi_id,
                ..Default::default()
            }
        }
    };
    form_page(&user, &pool, &target, entry, None).await
}

type FieldError = (&'static str, AuthError);

async fn form_page(
    user: &SessionUser,
    pool: &PgPool,
    target: &Target,
    entry: Entry,
    error: Option<FieldError>,
) -> Result<Response, AuthError> {
    let device = target.kind == Kind::Perangkat;
    let title = match (device, target.id.is_some()) {
        (true, true) => "Ubah perangkat",
        (true, false) => "Tambah perangkat",
        (false, true) => "Ubah lokasi",
        (false, false) => "Tambah lokasi",
    };
    let entity = if device { "perangkat" } else { "lokasi" };
    let action = match target.id {
        Some(id) => format!("{ROOT}/{entity}/{id}"),
        None => format!("{ROOT}/{entity}"),
    };
    let status = error.as_ref().map_or(StatusCode::OK, |(_, e)| e.status());
    let invalid = error.as_ref().map_or("", |(field, _)| *field);
    let feedback =
        |field: &str| {
            error.as_ref().filter(|(name,_)| *name==field).map(|(_,e)| view!{
            <small class="access-error" id="inv-error" role="alert">{e.to_string()}</small>
        })
        };
    let described = |field: &str| (invalid == field).then_some("inv-error");
    let extra = if device {
        let rooms = locations(pool).await?;
        if rooms.is_empty() {
            return Ok(message(
                StatusCode::CONFLICT,
                "Belum ada lokasi. Minta Admin menambahkan lokasi terlebih dahulu.",
            ));
        }
        let rooms = options(&rooms, entry.lokasi_id.parse().ok());
        view! {
            <label for="jenis">"Jenis perangkat (opsional)"</label>
            <input id="jenis" name="jenis" value=entry.jenis maxlength="100"
                aria-invalid=(invalid=="jenis").to_string() aria-describedby=described("jenis") autofocus={invalid == "jenis"}/>
            {feedback("jenis")}
            <label for="lokasi_id">"Lokasi"</label>
            <select id="lokasi_id" name="lokasi_id" required
                aria-invalid=(invalid=="lokasi_id").to_string() aria-describedby=described("lokasi_id") autofocus={invalid == "lokasi_id"}>
                <option value="">"Pilih lokasi"</option>{rooms}
            </select>
            {feedback("lokasi_id")}
        }.into_any()
    } else {
        view! {
            <label for="tipe">"Jenis lokasi"</label>
            <select id="tipe" name="tipe" required
                aria-invalid=(invalid=="tipe").to_string() aria-describedby=described("tipe") autofocus={invalid == "tipe"}>
                <option value="lab">"Lab"</option>
                <option value="kelas" selected={entry.tipe == "kelas"}>"Ruang kelas"</option>
            </select>
            {feedback("tipe")}
        }.into_any()
    };
    Ok(workspace(
        user,
        ROOT,
        title,
        status,
        view! {
            <p class="access-nav"><a href=ROOT>{icon("arrow-left")}"Kembali ke inventaris"</a></p>
            <h1>{title}</h1>
            <form class="access-form inv-form" method="post" action=action>
                <label for="kode">{if device {"Kode inventaris"} else {"Kode lokasi"}}</label>
                <input id="kode" name="kode" value=entry.kode required minlength="2" maxlength="32"
                    aria-invalid=(invalid=="kode").to_string() autofocus={invalid == "kode"}
                    aria-describedby=if invalid=="kode" {"inv-error code-help"} else {"code-help"}/>
                {feedback("kode")}
                <small id="code-help">"Gunakan 2–32 huruf atau angka. Tanda hubung dan garis bawah diperbolehkan."</small>
                <label for="nama">{format!("Nama {entity}")}</label>
                <input id="nama" name="nama" value=entry.nama required maxlength="100"
                    aria-invalid=(invalid=="nama").to_string() aria-describedby=described("nama") autofocus={invalid == "nama"}/>
                {feedback("nama")}
                {extra}
                <div class="inv-actions">
                    <button type="submit">{icon(if target.id.is_some(){"save"}else{"plus"})}{if target.id.is_some() {"Simpan perubahan"} else {title}}</button>
                    <a href=ROOT>"Batal"</a>
                </div>
            </form>
        },
    ))
}

fn validate(entry: &Entry, kind: &Kind) -> Result<(), FieldError> {
    if !(2..=32).contains(&entry.kode.len())
        || !entry
            .kode
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err((
            "kode",
            AuthError::Invalid("Periksa panjang dan karakter kode."),
        ));
    }
    if !(1..=100).contains(&entry.nama.chars().count()) || entry.nama.chars().any(char::is_control)
    {
        return Err((
            "nama",
            AuthError::Invalid("Isi nama dengan 1–100 karakter."),
        ));
    }
    match kind {
        Kind::Lokasi if !matches!(entry.tipe.as_str(), "lab" | "kelas") => {
            Err(("tipe", AuthError::Invalid("Pilih lab atau ruang kelas.")))
        }
        Kind::Perangkat
            if entry.jenis.chars().count() > 100 || entry.jenis.chars().any(char::is_control) =>
        {
            Err((
                "jenis",
                AuthError::Invalid("Gunakan maksimal 100 karakter untuk jenis perangkat."),
            ))
        }
        _ => Ok(()),
    }
}

async fn save(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(target): Path<Target>,
    Form(mut entry): Form<Entry>,
) -> Result<Response, AuthError> {
    user.require(target.access())?;
    entry.kode = entry.kode.trim().to_ascii_uppercase();
    entry.nama = entry.nama.trim().to_owned();
    entry.jenis = entry.jenis.trim().to_owned();
    if let Err(err) = validate(&entry, &target.kind) {
        return form_page(&user, &pool, &target, entry, Some(err)).await;
    }
    let result = match target.kind {
        Kind::Lokasi => {
            let query = match target.id {
                None => sqlx::query("INSERT INTO lokasi(kode,nama,tipe) VALUES($1,$2,$3)"),
                Some(id) => {
                    sqlx::query("UPDATE lokasi SET kode=$2,nama=$3,tipe=$4 WHERE id=$1 AND aktif")
                        .bind(id)
                }
            };
            query
                .bind(&entry.kode)
                .bind(&entry.nama)
                .bind(&entry.tipe)
                .execute(&pool)
                .await
        }
        Kind::Perangkat => {
            let room = entry.lokasi_id.parse::<i64>().ok();
            let valid: bool =
                sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM lokasi WHERE id=$1 AND aktif)")
                    .bind(room)
                    .fetch_one(&pool)
                    .await?;
            if !valid {
                let err = (
                    "lokasi_id",
                    AuthError::Invalid("Pilih lokasi aktif yang tersedia."),
                );
                return form_page(&user, &pool, &target, entry, Some(err)).await;
            }
            let query=match target.id {
                None => sqlx::query("INSERT INTO perangkat(kode,nama,jenis,lokasi_id) VALUES($1,$2,NULLIF($3,''),$4)"),
                Some(id) => sqlx::query("UPDATE perangkat SET kode=$2,nama=$3,jenis=NULLIF($4,''),lokasi_id=$5,diubah_pada=now()
                                         WHERE id=$1 AND status='aktif'").bind(id),
            };
            query
                .bind(&entry.kode)
                .bind(&entry.nama)
                .bind(&entry.jenis)
                .bind(room)
                .execute(&pool)
                .await
        }
    };
    match result {
        Ok(r) if r.rows_affected() == 0 => {
            if target.kind == Kind::Perangkat {
                let archived: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM perangkat WHERE id=$1 AND status='arsip')",
                )
                .bind(target.id)
                .fetch_one(&pool)
                .await?;
                if archived {
                    return Ok(message(
                        StatusCode::CONFLICT,
                        "Perangkat yang diarsipkan tidak dapat diubah.",
                    ));
                }
            }
            Ok(message(StatusCode::NOT_FOUND, "Data tidak ditemukan."))
        }
        Ok(_) => {
            let path = match target.kind {
                Kind::Perangkat => format!("{ROOT}?hasil=perangkat&kode={}", entry.kode),
                Kind::Lokasi => format!("{ROOT}?hasil=lokasi"),
            };
            Ok(Redirect::to(&path).into_response())
        }
        Err(sqlx::Error::Database(ref db)) if db.is_unique_violation() => {
            let notice = match target.kind {
                Kind::Lokasi => "Kode lokasi sudah digunakan. Pilih kode lain.",
                Kind::Perangkat => "Kode inventaris sudah digunakan. Pilih kode lain.",
            };
            form_page(
                &user,
                &pool,
                &target,
                entry,
                Some(("kode", AuthError::Conflict(notice))),
            )
            .await
        }
        Err(err) => Err(err.into()),
    }
}

async fn archive(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageDevices)?;
    let result = sqlx::query(
        "UPDATE perangkat SET status='arsip',diubah_pada=now() WHERE id=$1 AND status='aktif'",
    )
    .bind(id)
    .execute(&pool)
    .await?;
    if result.rows_affected() == 0 {
        return Ok(message(
            StatusCode::NOT_FOUND,
            "Perangkat aktif tidak ditemukan.",
        ));
    }
    Ok(Redirect::to("/lokasi-perangkat?hasil=arsip").into_response())
}

async fn history(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    let user = match user {
        Ok(user) => user,
        Err(err) => return Ok(page_error(err)),
    };
    if let Err(err) = user.require(Access::ManageDevices) {
        return Ok(page_error(err));
    }
    let row = sqlx::query_as::<_, (String, String, String, String, Option<String>)>(
        "SELECT d.kode,d.nama,d.status,l.nama,d.catatan_kondisi
         FROM perangkat d JOIN lokasi l ON l.id=d.lokasi_id WHERE d.id=$1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?;
    let Some((code, name, status, room, condition_note)) = row else {
        return Ok(message(StatusCode::NOT_FOUND, "Perangkat tidak ditemukan."));
    };
    let assessments = sqlx::query_as::<_, (i64, String, String, String, i32)>(
        "SELECT p.id,to_char(p.tanggal_pemeriksaan,'DD-MM-YYYY'),p.referensi,p.status,v.nomor
         FROM penilaian p JOIN versi_kriteria v ON v.id=p.versi_id
         WHERE p.perangkat_id=$1 AND (p.pengguna_id=$2 OR $3='admin')
         ORDER BY p.tanggal_pemeriksaan DESC,p.id DESC",
    )
    .bind(id)
    .bind(user.id)
    .bind(user.role.code())
    .fetch_all(&pool)
    .await?;
    let empty = assessments.is_empty();
    let rows=assessments.into_iter().map(|(pid,date,reference,state,version)| view! {
        <li>
            <a href=format!("/penilaian#p{pid}")>{format!("Penilaian #{pid}")}</a>
            {format!(" · {date} · Versi {version} · ")}{if state=="draft" {"Draf"} else {"Final"}}
            <p>{reference}</p>
        </li>
    }).collect_view();
    Ok(workspace(
        &user,
        ROOT,
        "Riwayat perangkat",
        StatusCode::OK,
        view! {
            <p class="access-nav"><a href=ROOT>{icon("arrow-left")}"Kembali ke inventaris"</a></p>
            <h1>"Riwayat perangkat"</h1>
            <p class="inv-description"><strong>{code}</strong>{format!(" · {name} · {room} · {status}")}</p>
            {condition_note.map(|note| view! { <p class="device-condition">{note}</p> })}
            {empty.then(|| view! { <p role="status">"Belum ada penilaian yang dapat Anda lihat untuk perangkat ini."</p> })}
            <ul class="access-list">{rows}</ul>
        },
    ))
}
