use crate::{icons::icon, server::ui::workspace};
use axum::{
    Extension, Form, Router,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use lab_experiments::{Dataset, Rule, Sample};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::{PgConnection, PgPool, Row};

use super::auth::{Access, AuthError, SameOrigin, SessionUser, page_error, protected_page};
use lab_experiments::{Evaluation, Model};

mod evaluation;
mod prediction;

fn decode<T: serde::de::DeserializeOwned>(json: &str) -> Result<T, AuthError> {
    serde_json::from_str(json).map_err(|_| AuthError::Internal)
}

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/prediksi", get(prediction::form).post(prediction::submit))
        .route("/evaluasi", get(evaluation::index))
        .route("/evaluasi/{id}", get(evaluation::detail))
        .route("/evaluasi/{id}/aktifkan", post(prediction::activate))
        .route("/evaluasi/{id}/pembanding", post(evaluation::compare))
        .route("/hasil-wp/{id}/label", get(labels).post(set_rule))
        .route("/hasil-wp/{id}/dataset", post(publish))
}

fn message(status: StatusCode, back: String, text: &str) -> Response {
    let text = text.to_owned();
    protected_page(
        "Periksa permintaan",
        status,
        view! {
            <h1>"Periksa permintaan"</h1>
            <p role="alert" class="access-error">{text}</p>
            <a href=back>"Kembali"</a>
        },
    )
}

fn invalid(back: String, text: &str) -> Response {
    message(StatusCode::UNPROCESSABLE_ENTITY, back, text)
}

fn rule_path(id: i64) -> String {
    format!("/hasil-wp/{id}/label")
}

// The WP transaction or the authenticated Admin transaction owns these writes.
pub(super) async fn label_process(
    conn: &mut PgConnection,
    id: i64,
    version: i64,
) -> Result<(), sqlx::Error> {
    let latest: Option<(i64, String)> = sqlx::query_as(
        "SELECT id,batas FROM aturan_label WHERE versi_id=$1 ORDER BY id DESC LIMIT 1",
    )
    .bind(version)
    .fetch_optional(&mut *conn)
    .await?;
    let Some((rule_id, text)) = latest else {
        return Ok(());
    };
    let rule = Rule::parse(&text).map_err(|e| sqlx::Error::Protocol(e.to_string()))?;
    let rows: Vec<(i64, f64)> = sqlx::query_as("SELECT id,s FROM hasil_wp WHERE proses_id=$1")
        .bind(id)
        .fetch_all(&mut *conn)
        .await?;
    let mut ids = Vec::new();
    let mut labels = Vec::new();
    for (result, s) in rows {
        let index = rule.class(s).ok_or(sqlx::Error::RowNotFound)?;
        ids.push(result);
        labels.push(rule.names[index].clone());
    }
    sqlx::query(
        "INSERT INTO label_hasil_wp(hasil_id,aturan_id,kategori)
                 SELECT h,$1,k FROM unnest($2::bigint[],$3::text[]) AS t(h,k)",
    )
    .bind(rule_id)
    .bind(ids)
    .bind(labels)
    .execute(&mut *conn)
    .await?;
    sqlx::query("UPDATE proses_wp SET aturan_id=$1 WHERE id=$2 AND versi_id=$3")
        .bind(rule_id)
        .bind(id)
        .bind(version)
        .execute(conn)
        .await?;
    Ok(())
}

#[derive(Deserialize, Default)]
struct RuleForm {
    #[serde(default)]
    batas: String,
    #[serde(default)]
    dasar: String,
}

async fn labels(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    let user = match user.and_then(|u| u.require(Access::ManageConfiguration).map(|()| u)) {
        Ok(u) => u,
        Err(e) => return Ok(page_error(e)),
    };
    rule_page(&user, &pool, id, RuleForm::default(), None).await
}

async fn rule_page(
    user: &SessionUser,
    pool: &PgPool,
    id: i64,
    form: RuleForm,
    error: Option<&'static str>,
) -> Result<Response, AuthError> {
    let row = sqlx::query(
        "SELECT p.versi_nomor,p.aturan_id,a.batas,a.dasar,d.id AS dataset,
         (SELECT count(*) FROM hasil_wp WHERE proses_id=p.id) AS jumlah
         FROM proses_wp p LEFT JOIN aturan_label a ON a.id=p.aturan_id
         LEFT JOIN dataset_ml d ON d.proses_id=p.id AND d.aturan_id=a.id WHERE p.id=$1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or(AuthError::NotFound)?;
    let number: i32 = row.try_get("versi_nomor")?;
    let count: i64 = row.try_get("jumlah")?;
    let dataset: Option<i64> = row.try_get("dataset")?;
    let current: Option<i64> = row.try_get("aturan_id")?;
    let limits: Option<String> = row.try_get("batas")?;
    let basis: Option<String> = row.try_get("dasar")?;
    let status = if error.is_some() {
        StatusCode::UNPROCESSABLE_ENTITY
    } else {
        StatusCode::OK
    };
    Ok(workspace(
        user,
        "/hasil-wp",
        "Label dan dataset",
        status,
        view! {
            <p class="access-nav"><a href=format!("/hasil-wp/{id}")>{icon("arrow-left")}"Kembali ke laporan"</a></p>
            <h1>"Label dan dataset"</h1>
            <p>{format!("Proses WP #{id} · Versi {number} · {count} perangkat")}</p>
            {if let Some(r)=current {view!{
                <section class="wp-assessment">
                    <h2>{format!("Aturan #{r} · Batas bawah S")}</h2>
                    <p class="ml-lines">{limits}</p><p>{basis}</p>
                </section>
            }.into_any()}else{view!{<p role="status">"Belum ada aturan. Dataset belum dapat diterbitkan."</p>}.into_any()}}
            <div class="split-content label-groups"><section><h2>"Aturan baru"</h2>
            <p>"Gunakan keputusan wawancara. Aturan diterapkan pada laporan ini dan perhitungan berikutnya dengan versi yang sama. Label versi lama tetap tersimpan."</p>
            <form method="post" class="access-form ml-form" action=rule_path(id)>
                {error.map(|text|view!{<p id="rule-error" class="access-error" role="alert">{text}</p>})}
                <label for="batas">"Batas bawah dan nama kategori"</label>
                <small id="batas-help">"Satu baris per kategori dengan format angka = nama. Mulai dari 0 dan urutkan naik. S yang tepat di batas masuk kategori pada baris itu."</small>
                <textarea id="batas" rows="4" name="batas" maxlength="4000" required aria-describedby="batas-help">{form.batas}</textarea>
                <label for="dasar">"Dasar keputusan dan acuan wawancara"</label>
                <textarea id="dasar" rows="2" name="dasar" maxlength="500" required>{form.dasar}</textarea>
                <button>{icon("save")}"Simpan dan terapkan aturan"</button>
            </form>
            </section><section><h2>"Dataset pelatihan"</h2>
            <p>"Gunakan satu proses dengan minimal 60 perangkat berbeda, 5–6 kriteria, referensi sumber pada setiap penilaian, dan contoh untuk semua kategori."</p>
            {match (current,dataset) {
                (_,Some(d))=>view!{<p role="status">{format!("Dataset #{d} sudah diterbitkan untuk pelatihan lokal.")}</p>}.into_any(),
                (Some(r),None) if count>=60=>view!{
                    <form class="access-form ml-form" method="post" action=format!("/hasil-wp/{id}/dataset")>
                        <input type="hidden" name="aturan" value=r.to_string()/>
                        <label class="wp-choice"><input type="checkbox" name="izin" value="ya" required/>
                        "Saya telah memeriksa sumber dan izin penggunaan data lapangan serta aturan label ini."</label>
                        <button>{icon("database")}"Terbitkan dataset privat"</button>
                    </form>
                }.into_any(),
                _=>view!{<p role="status">"Lengkapi persyaratan sebelum menerbitkan dataset."</p>}.into_any()
            }}</section></div>
        },
    ))
}

async fn set_rule(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(form): Form<RuleForm>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let basis = form.dasar.trim();
    let problem =
        if basis.is_empty() || basis.chars().count() > 500 || form.batas.chars().count() > 4000 {
            Some("Lengkapi dasar keputusan hingga 500 karakter dan aturan hingga 4000 karakter.")
        } else {
            Rule::parse(&form.batas).err()
        };
    if let Some(err) = problem {
        return rule_page(&user, &pool, id, form, Some(err)).await;
    }
    let mut tx = pool.begin().await?;
    let version:i64=sqlx::query_scalar("SELECT v.id FROM proses_wp p JOIN versi_kriteria v ON v.id=p.versi_id WHERE p.id=$1 FOR UPDATE OF v,p")
        .bind(id).fetch_optional(&mut *tx).await?.ok_or(AuthError::NotFound)?;
    sqlx::query("INSERT INTO aturan_label(versi_id,batas,dasar,pembuat_id) VALUES($1,$2,$3,$4)")
        .bind(version)
        .bind(form.batas.trim())
        .bind(basis)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    label_process(&mut tx, id, version).await?;
    tx.commit().await?;
    Ok(Redirect::to(&rule_path(id)).into_response())
}

#[derive(Deserialize)]
struct Publish {
    aturan: Option<i64>,
    izin: Option<String>,
}

async fn publish(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(form): Form<Publish>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let mut tx = pool.begin().await?;
    let (version, rule_id, text): (i64, Option<i64>, Option<String>) = sqlx::query_as(
        "SELECT p.versi_id,p.aturan_id,a.batas FROM proses_wp p
         LEFT JOIN aturan_label a ON a.id=p.aturan_id WHERE p.id=$1 FOR UPDATE OF p",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?
    .ok_or(AuthError::NotFound)?;
    let (Some(rule_id), Some(text)) = (rule_id, text) else {
        return Ok(invalid(
            rule_path(id),
            "Tetapkan aturan label terlebih dahulu.",
        ));
    };
    if form.aturan != Some(rule_id) || form.izin.as_deref() != Some("ya") {
        return Ok(invalid(
            rule_path(id),
            "Periksa kembali versi aturan dan izin penggunaan data.",
        ));
    }
    let rule = Rule::parse(&text).map_err(AuthError::Invalid)?;
    let features: Vec<i64> = sqlx::query_scalar(
        "SELECT konfigurasi_id FROM kriteria_proses_wp WHERE proses_id=$1 ORDER BY urutan",
    )
    .bind(id)
    .fetch_all(&mut *tx)
    .await?;
    let rows = sqlx::query(
        "SELECT h.id,h.perangkat_id,h.penilaian_id,h.s,l.kategori, p.referensi,
            p.status='final' AND p.versi_id=$2 AND p.perangkat_id=h.perangkat_id AS valid,
            ARRAY(SELECT n.nilai::text FROM nilai_hasil_wp n JOIN kriteria_proses_wp c
             ON c.proses_id=n.proses_id AND c.konfigurasi_id=n.konfigurasi_id
             WHERE n.hasil_id=h.id ORDER BY c.urutan) AS nilai
         FROM hasil_wp h JOIN penilaian p ON p.id=h.penilaian_id
         LEFT JOIN label_hasil_wp l ON l.hasil_id=h.id AND l.aturan_id=$3
         WHERE h.proses_id=$1 ORDER BY h.perangkat_id",
    )
    .bind(id)
    .bind(version)
    .bind(rule_id)
    .fetch_all(&mut *tx)
    .await?;
    let mut samples = Vec::new();
    for row in rows {
        let class = rule
            .class(row.try_get("s")?)
            .ok_or(AuthError::Invalid("Skor S tidak sah."))?;
        let label: Option<String> = row.try_get("kategori")?;
        if !row.try_get::<bool, _>("valid")?
            || label.as_ref() != Some(&rule.names[class])
            || row.try_get::<String, _>("referensi")?.trim().is_empty()
        {
            return Ok(invalid(
                rule_path(id),
                "Periksa status final, asal penilaian, label, dan referensi setiap perangkat.",
            ));
        }
        let values = row
            .try_get::<Vec<String>, _>("nilai")?
            .iter()
            .map(|s| s.parse::<f64>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| AuthError::Invalid("Nilai fitur tidak sah."))?;
        samples.push(Sample {
            result: row.try_get("id")?,
            device: row.try_get("perangkat_id")?,
            assessment: row.try_get("penilaian_id")?,
            class,
            values,
        });
    }
    let data = Dataset {
        process: id,
        version,
        rule: rule_id,
        features,
        labels: rule.names,
        samples,
    };
    if let Err(reason) = data.validate() {
        return Ok(invalid(rule_path(id), reason));
    }
    sqlx::query("INSERT INTO dataset_ml(proses_id,aturan_id,pembuat_id,isi) VALUES($1,$2,$3,$4::text::jsonb)
                 ON CONFLICT(proses_id,aturan_id) DO NOTHING")
        .bind(id).bind(rule_id).bind(user.id).bind(serde_json::to_string(&data).map_err(|_|AuthError::Internal)?)
        .execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(Redirect::to(&rule_path(id)).into_response())
}
