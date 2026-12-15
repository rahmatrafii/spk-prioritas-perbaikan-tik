use super::*;
use std::collections::HashMap;

#[derive(Deserialize)]
pub(super) struct Choice {
    alasan: String,
}

pub(super) async fn activate(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(choice): Form<Choice>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let reason = choice.alasan.trim();
    if reason.is_empty() || reason.chars().count() > 500 {
        return Ok(invalid(
            format!("/evaluasi/{id}"),
            "Catat alasan pemilihan model dalam 1–500 karakter.",
        ));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("LOCK TABLE model_klasifikasi IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    let ok: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM eksperimen_ml e JOIN pelatihan t ON t.id=e.pelatihan_id
            JOIN dataset_ml d ON d.id=t.dataset_id JOIN aturan_label a ON a.id=d.aturan_id
            JOIN versi_kriteria v ON v.id=a.versi_id WHERE e.id=$1 AND v.status='aktif'
            AND a.id=(SELECT max(id) FROM aturan_label WHERE versi_id=v.id))",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await?;
    if !ok {
        return Ok(message(
            StatusCode::CONFLICT,
            "/evaluasi".into(),
            "Model tidak cocok dengan versi kriteria atau aturan terbaru.",
        ));
    }
    sqlx::query("UPDATE model_klasifikasi SET aktif=false WHERE aktif")
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO model_klasifikasi(eksperimen_id,alasan,pembuat_id) VALUES($1,$2,$3)")
        .bind(id)
        .bind(reason)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Redirect::to("/prediksi").into_response())
}

struct Field {
    id: i64,
    name: String,
    options: Vec<(i64, String, f64)>,
}

pub(super) async fn form(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
) -> Result<Response, AuthError> {
    let user = match user.and_then(|u| u.require(Access::Predict).map(|()| u)) {
        Ok(u) => u,
        Err(e) => return Ok(page_error(e)),
    };
    render(&user, &pool, None).await
}
pub(super) async fn submit(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Result<Response, AuthError> {
    user.require(Access::Predict)?;
    render(&user, &pool, Some(fields)).await
}

async fn render(
    user: &SessionUser,
    pool: &PgPool,
    input: Option<Vec<(String, String)>>,
) -> Result<Response, AuthError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await?;
    let row=sqlx::query(
        "SELECT m.id,e.id AS experiment,e.model,e.artefak::text AS data,v.id AS version,v.nomor,d.aturan_id
         FROM model_klasifikasi m JOIN eksperimen_ml e ON e.id=m.eksperimen_id
         JOIN pelatihan t ON t.id=e.pelatihan_id JOIN dataset_ml d ON d.id=t.dataset_id
         JOIN aturan_label a ON a.id=d.aturan_id JOIN versi_kriteria v ON v.id=a.versi_id
         WHERE m.aktif AND v.status='aktif' AND a.id=(SELECT max(id) FROM aturan_label WHERE versi_id=v.id)")
        .fetch_optional(&mut *tx).await?;
    let Some(row) = row else {
        let status = if input.is_some() {
            StatusCode::CONFLICT
        } else {
            StatusCode::OK
        };
        return Ok(workspace(
            user,
            "/prediksi",
            "Prediksi prioritas",
            status,
            view! {

                <h1>"Prediksi prioritas"</h1>
                <section class="panel empty model-empty">{icon("brain-circuit")}<p role="status">"Belum ada model aktif yang cocok dengan kriteria dan aturan label saat ini."</p>
                <p>"Admin dapat memilih model setelah pelatihan dan evaluasi."</p>
                <a class="access-button" href="/evaluasi">{icon("chart-spline")}"Lihat evaluasi model"</a></section>
            },
        ));
    };
    let mid: i64 = row.try_get("id")?;
    let version: i64 = row.try_get("version")?;
    let number: i32 = row.try_get("nomor")?;
    let rule: i64 = row.try_get("aturan_id")?;
    let name: String = row.try_get("model")?;
    let experiment: i64 = row.try_get("experiment")?;
    let model: Model = decode(row.try_get("data")?)?;
    let scales = sqlx::query_as::<_, (i64, String, i64, String, String)>(
        "SELECT c.id,c.nama_tampil,s.id,s.kode || ' · ' || s.label,s.nilai_numerik::text
         FROM konfigurasi_kriteria c JOIN skala_penilaian s ON s.konfigurasi_id=c.id
         WHERE c.versi_id=$1 ORDER BY c.urutan,s.id",
    )
    .bind(version)
    .fetch_all(&mut *tx)
    .await?;
    tx.commit().await?;
    let mut fields: Vec<Field> = Vec::new();
    for (id, name, sid, label, value) in scales {
        if fields.last().is_none_or(|f| f.id != id) {
            fields.push(Field {
                id,
                name,
                options: vec![],
            })
        }
        let x = value.parse::<f64>().map_err(|_| AuthError::Internal)?;
        fields
            .last_mut()
            .ok_or(AuthError::Internal)?
            .options
            .push((sid, label, x));
    }
    if fields
        .iter()
        .map(|f| f.id)
        .ne(model.features.iter().copied())
    {
        return Ok(message(
            StatusCode::CONFLICT,
            "/evaluasi".into(),
            "Urutan fitur model tidak cocok. Periksa konfigurasi.",
        ));
    }
    let sent = input.is_some();
    let mut selected = HashMap::new();
    for (key, value) in input.unwrap_or_default() {
        if selected.insert(key, value).is_some() {
            return Ok(invalid(
                "/prediksi".into(),
                "Setiap pilihan hanya boleh dikirim satu kali.",
            ));
        }
    }
    if sent && selected.remove("model").and_then(|v| v.parse().ok()) != Some(mid) {
        return Ok(message(
            StatusCode::CONFLICT,
            "/prediksi".into(),
            "Model telah berubah. Buka kembali form prediksi.",
        ));
    }
    let mut values = Vec::new();
    let mut bad = false;
    let mut controls = Vec::new();
    for f in fields {
        let key = format!("c-{}", f.id);
        let sid = selected.remove(&key).and_then(|v| v.parse::<i64>().ok());
        let value = f.options.iter().find(|o| Some(o.0) == sid).map(|o| o.2);
        if let Some(x) = value {
            values.push(x)
        }
        let missing = sent && value.is_none();
        let focus = missing && !bad;
        bad |= missing;
        let error_id = format!("error-{}", f.id);
        let options = f
            .options
            .into_iter()
            .map(|(id, label, _)| {
                view! {
                    <option value=id.to_string() selected={Some(id)==sid}>{label}</option>
                }
            })
            .collect_view();
        controls.push(view!{
            <label for=key.clone()>{f.name}</label>
            <select id=key.clone() name=key required autofocus=focus aria-invalid=missing.to_string()
                aria-describedby=missing.then(||error_id.clone())>
                <option value="">"Pilih kondisi"</option>{options}
            </select>
            {missing.then(||view!{<p id=error_id class="access-error">"Pilih nilai yang sesuai dengan skala ini."</p>})}
        });
    }
    if !selected.is_empty() {
        return Ok(invalid(
            "/prediksi".into(),
            "Kolom tidak sesuai dengan model.",
        ));
    }
    let answer = if sent && !bad {
        let index = model.predict(&values).map_err(AuthError::Invalid)?;
        Some(model.labels[index].clone())
    } else {
        None
    };
    let status = if bad {
        StatusCode::UNPROCESSABLE_ENTITY
    } else {
        StatusCode::OK
    };
    Ok(workspace(
        user,
        "/prediksi",
        "Prediksi prioritas",
        status,
        view! {

            <h1>"Prediksi prioritas"</h1>
            <p>{format!("Model #{mid} · {name} · Versi {number} · Aturan #{rule}")}</p>
            {answer.map(|text|view!{
                <section class="prediction-result" role="status"><h2>"Hasil prediksi"</h2>
                <strong>{text}</strong><p>"Gunakan hasil ini sebagai pertimbangan bersama teknisi."</p></section>
            })}
            <p>"Pilih kondisi satu perangkat. Prediksi ini tidak mengubah penilaian atau hasil WP."</p>
            <form class="access-form ml-form" action="/prediksi" method="post">
                <input type="hidden" name="model" value=mid.to_string()/>
                {controls}
                <button>{icon("brain-circuit")}"Prediksi prioritas"</button>
                {sent.then(||view!{<a class="row-link" href="/prediksi">{icon("rotate-ccw")}"Prediksi perangkat lain"</a>})}
            </form>
            <p><a class="row-link" href=format!("/evaluasi/{experiment}")>{icon("chart-spline")}"Lihat evaluasi model ini"</a></p>
        },
    ))
}
