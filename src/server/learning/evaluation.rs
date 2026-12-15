use super::*;
use axum::extract::Query;

#[derive(Deserialize)]
pub(super) struct Filter {
    dataset: Option<i64>,
}

pub(super) async fn index(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Query(filter): Query<Filter>,
) -> Result<Response, AuthError> {
    let user = match user.and_then(|u| u.require(Access::ReadResults).map(|()| u)) {
        Ok(u) => u,
        Err(e) => return Ok(page_error(e)),
    };
    let rows=sqlx::query(
        "SELECT t.id AS batch,t.dataset_id,t.seed,d.aturan_id,v.nomor,e.id,e.model,e.split,
         (e.evaluasi->>'accuracy')::float8 AS accuracy,(e.evaluasi->>'macro_f1')::float8 AS f1,
         m.id IS NOT NULL AND v.status='aktif' AND a.id=(SELECT max(id) FROM aturan_label WHERE versi_id=v.id) AS active
         FROM eksperimen_ml e JOIN pelatihan t ON t.id=e.pelatihan_id
         JOIN dataset_ml d ON d.id=t.dataset_id JOIN aturan_label a ON a.id=d.aturan_id
         JOIN versi_kriteria v ON v.id=a.versi_id LEFT JOIN model_klasifikasi m ON m.eksperimen_id=e.id AND m.aktif
         WHERE $1::bigint IS NULL OR d.id=$1
         ORDER BY t.id DESC,e.split,e.model")
        .bind(filter.dataset)
        .fetch_all(&pool).await?;
    let empty = rows.is_empty();
    let mut cards = vec![];
    for group in rows.chunk_by(|a, b| a.get::<i64, _>("batch") == b.get::<i64, _>("batch")) {
        let head = &group[0];
        let batch: i64 = head.try_get("batch")?;
        let seed: i64 = head.try_get("seed")?;
        let data: i64 = head.try_get("dataset_id")?;
        let version: i32 = head.try_get("nomor")?;
        let rule: i64 = head.try_get("aturan_id")?;
        let mut models = vec![];
        for row in group {
            let id: i64 = row.try_get("id")?;
            let name: String = row.try_get("model")?;
            let split: i32 = row.try_get("split")?;
            let active: bool = row.try_get("active")?;
            let acc: f64 = row.try_get("accuracy")?;
            let f1: f64 = row.try_get("f1")?;
            models.push(view!{
                <tr>
                    <th scope="row"><a href=format!("/evaluasi/{id}")>{format!("{name} · #{id}")}</a>
                        {active.then(||view!{<span class="inv-state">"Aktif"</span>})}</th>
                    <td class="wp-number">{format!("{split}:{}",100-split)}</td>
                    <td class="wp-number">{format!("{:.2}%",acc*100.)}</td>
                    <td class="wp-number">{format!("{f1:.3}")}</td>
                </tr>
            });
        }
        let title = format!("batch-{batch}");
        cards.push(view! {
            <section class="experiment">
                <h2 id=title.clone()>{format!("Pelatihan #{batch}")}</h2>
                <p>{format!("Dataset #{data} · Versi {version} · Aturan #{rule} · Seed {seed}")}</p>
                {filter.dataset.is_none().then(||view!{
                    <a class="row-link" href=format!("/evaluasi?dataset={data}")>{icon("list-filter")}{format!("Lihat hanya dataset #{data}")}</a>
                })}
                <div class="wp-table ml-scores" role="region" tabindex="0" aria-labelledby=title>
                    <table><thead><tr><th scope="col">"Eksperimen"</th><th scope="col">"Split"</th>
                        <th scope="col">"Akurasi"</th><th scope="col">"Macro-F1"</th></tr></thead>
                        <tbody>{models}</tbody></table>
                </div>
            </section>
        });
    }
    Ok(workspace(
        &user,
        "/evaluasi",
        "Evaluasi model",
        StatusCode::OK,
        view! {
            <article class="wp-report">
                <h1>"Evaluasi model"</h1>
                {filter.dataset.map(|_|view!{<p><a href="/evaluasi">"Tampilkan semua dataset"</a></p>})}
                {if empty && filter.dataset.is_some(){view!{<p role="status">"Tidak ada eksperimen untuk dataset ini."</p>}.into_any()}
                 else if empty{view!{<p role="status">"Belum ada hasil pelatihan. Admin perlu menerbitkan dataset dari laporan WP sebelum tim melatih model."</p>}.into_any()}
                 else{view!{<p>"Pilih eksperimen untuk memeriksa skor per kelas dan pembandingan dengan narasumber."</p>}.into_any()}}
                {cards}
                <p><a class="access-button access-secondary" href="/hasil-wp">{icon("chart-no-axes-column")}"Lihat hasil WP"</a></p>
            </article>
        },
    ))
}

fn score_table(data: &Dataset, eval: &Evaluation) -> impl IntoView + use<> {
    let headers = data
        .labels
        .iter()
        .map(|label| view! {<th scope="col">{label.clone()}</th>})
        .collect_view();
    let matrix = data
        .labels
        .iter()
        .zip(&eval.matrix)
        .map(|(name, counts)| {
            let values = counts
                .iter()
                .map(|&n| view! {<td class="wp-number">{n}</td>})
                .collect_view();
            view! {<tr><th scope="row">{name.clone()}</th>{values}</tr>}
        })
        .collect_view();
    let scores=data.labels.iter().zip(&eval.scores).map(|(name,s)|view!{
        <tr><th scope="row">{name.clone()}</th>
            <td>{s.support}</td>
            <td>{format!("{:.3}",s.precision)}</td><td>{format!("{:.3}",s.recall)}</td><td>{format!("{:.3}",s.f1)}</td>
        </tr>
    }).collect_view();
    view! {
        <h2>"Hasil pada data uji"</h2>
        <div class="score-pair">
            <div><span>"Akurasi"</span><strong>{format!("{:.2}%",100.*eval.accuracy)}</strong></div>
            <div><span>"Macro-F1"</span><strong>{format!("{:.3}",eval.macro_f1)}</strong></div>
        </div>
        <div class="wp-table ml-scores" tabindex="0" role="region" aria-labelledby="kelas">
            <table><caption id="kelas">"Skor per kelas"</caption>
                <thead><tr><th scope="col">"Kategori"</th><th scope="col">"Jumlah uji"</th>
                    <th scope="col">"Precision"</th><th scope="col">"Recall"</th><th scope="col">"F1"</th></tr></thead>
                <tbody>{scores}</tbody>
            </table>
        </div>
        <p>"Nilai dengan penyebut nol ditampilkan sebagai 0. Periksa jumlah sampel sebelum menafsirkan hasil."</p>
        <div class="wp-table ml-scores" tabindex="0" role="region" aria-labelledby="matrix">
            <table><caption id="matrix">"Confusion matrix"</caption>
                <thead><tr><th scope="col">"WP ↓ / Prediksi →"</th>{headers}</tr></thead>
                <tbody>{matrix}</tbody>
            </table>
        </div>
        <details class="cr-panel">
            <summary>"Pembagian data dan parameter"</summary>
            <p>{eval.settings.clone()}</p>
            <p>{format!("Urutan ID konfigurasi {:?}",data.features)}</p>
            <p>{format!("ID hasil WP latih {:?}",eval.train)}</p>
            <p>{format!("ID hasil WP uji {:?}",eval.test)}</p>
        </details>
    }
}

pub(super) async fn detail(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    let user = match user {
        Ok(user) => user,
        Err(e) => return Ok(page_error(e)),
    };
    user.require(Access::ReadResults)?;
    let admin = user.require(Access::ManageConfiguration).is_ok();
    let row=sqlx::query(
        "SELECT e.model,e.split,e.evaluasi::text AS stats,e.artefak::text AS artifact,
                t.seed,d.id AS dataset,d.isi::text AS source,a.batas,v.nomor,
                v.status='aktif' AND a.id=(SELECT max(id) FROM aturan_label WHERE versi_id=v.id) AS compatible,
                m.alasan,m.aktif
         FROM eksperimen_ml e JOIN pelatihan t ON t.id=e.pelatihan_id
         JOIN dataset_ml d ON d.id=t.dataset_id JOIN aturan_label a ON a.id=d.aturan_id
         JOIN versi_kriteria v ON v.id=a.versi_id LEFT JOIN LATERAL
         (SELECT alasan,aktif FROM model_klasifikasi WHERE eksperimen_id=e.id ORDER BY id DESC LIMIT 1) m ON true
         WHERE e.id=$1").bind(id).fetch_optional(&pool).await?.ok_or(AuthError::NotFound)?;
    let name: String = row.try_get("model")?;
    let split: i32 = row.try_get("split")?;
    let seed: i64 = row.try_get("seed")?;
    let dataset: i64 = row.try_get("dataset")?;
    let version: i32 = row.try_get("nomor")?;
    let limits: String = row.try_get("batas")?;
    let eligible: bool = row.try_get("compatible")?;
    let active = eligible && row.try_get::<Option<bool>, _>("aktif")?.unwrap_or_default();
    let reason: Option<String> = row.try_get("alasan")?;
    let data: Dataset = decode(row.try_get("source")?)?;
    let model: Model = decode(row.try_get("artifact")?)?;
    let stats: Evaluation = decode(row.try_get("stats")?)?;
    let scores = score_table(&data, &stats);
    let comparison = comparisons(&pool, id, dataset, &data, &model, &stats, admin).await?;
    Ok(workspace(
        &user,
        "/evaluasi",
        "Rincian evaluasi",
        StatusCode::OK,
        view! {
            <article class="wp-report">
                <p class="access-nav"><a href="/evaluasi">{icon("arrow-left")}"Kembali ke evaluasi"</a></p>
                <h1>{format!("{name} · #{id}")}</h1>
                <p>{format!("Split {split}:{} · {} latih · {} uji · Seed {seed}",100-split,stats.train.len(),stats.test.len())}</p>
                <p><a href=format!("/hasil-wp/{}",data.process)>{format!("Proses WP #{}",data.process)}</a>
                    {format!(" · Dataset #{dataset} · Versi {version} · Aturan #{}",data.rule)}</p>
                <details class="cr-panel"><summary>"Batas bawah S untuk tiap kategori"</summary><p class="ml-lines">{limits}</p></details>
                {scores}
                <h2>"Status model"</h2>
                <p>{if active{"Aktif untuk prediksi."}else if eligible{"Belum aktif."}else{"Tidak cocok dengan versi kriteria atau aturan label terbaru."}}</p>
                {reason.map(|text|view!{<p>"Alasan pilihan terakhir · "{text}</p>})}
                {(admin && eligible && !active).then(||view!{
                    <form method="post" class="access-form ml-form" aria-label="Pemilihan model" action=format!("/evaluasi/{id}/aktifkan")>
                        <label for="alasan">"Alasan memilih model ini"</label>
                        <textarea id="alasan" name="alasan" rows="2" required maxlength="500"></textarea>
                        <small>"Model ini akan menggantikan model aktif sebelumnya."</small>
                        <button>{icon("circle-check")}"Aktifkan model"</button>
                    </form>
                })}
                {comparison}
            </article>
        },
    ))
}

#[derive(Deserialize)]
pub(super) struct Comparison {
    hasil: i64,
    kategori: String,
    referensi: String,
    #[serde(default)]
    catatan: String,
}

pub(super) async fn compare(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
    Form(form): Form<Comparison>,
) -> Result<Response, AuthError> {
    user.require(Access::ManageConfiguration)?;
    let back = format!("/evaluasi/{id}");
    let reference = form.referensi.trim();
    let note = form.catatan.trim();
    if reference.is_empty() || reference.chars().count() > 200 || note.chars().count() > 500 {
        return Ok(invalid(
            back,
            "Periksa referensi keputusan dan panjang catatan.",
        ));
    }
    let (dataset, source): (i64, String) = sqlx::query_as(
        "SELECT d.id,d.isi::text FROM eksperimen_ml e JOIN pelatihan t ON t.id=e.pelatihan_id
         JOIN dataset_ml d ON d.id=t.dataset_id WHERE e.id=$1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or(AuthError::NotFound)?;
    let data: Dataset = decode(&source)?;
    if !data.samples.iter().any(|s| s.result == form.hasil) || !data.labels.contains(&form.kategori)
    {
        return Ok(invalid(
            back,
            "Pilih perangkat dan kategori dari dataset ini.",
        ));
    }
    sqlx::query(
        "INSERT INTO pembanding_narasumber(dataset_id,hasil_id,kategori,referensi,catatan,dicatat_oleh)
         VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(dataset_id,hasil_id) DO UPDATE SET
         kategori=EXCLUDED.kategori,referensi=EXCLUDED.referensi,catatan=EXCLUDED.catatan,
         dicatat_oleh=EXCLUDED.dicatat_oleh,dicatat_pada=now()")
        .bind(dataset).bind(form.hasil).bind(form.kategori).bind(reference).bind(note).bind(user.id)
        .execute(&pool).await?;
    Ok(Redirect::to(&format!("{back}#pembanding")).into_response())
}

async fn comparisons(
    pool: &PgPool,
    id: i64,
    dataset: i64,
    data: &Dataset,
    model: &Model,
    stats: &Evaluation,
    admin: bool,
) -> Result<impl IntoView + use<>, AuthError> {
    let rows = sqlx::query(
        "SELECT h.id,h.perangkat_kode,b.kategori,b.catatan,b.referensi
         FROM hasil_wp h LEFT JOIN pembanding_narasumber b ON h.id=b.hasil_id AND b.dataset_id=$1
         WHERE h.proses_id=$2 ORDER BY h.perangkat_kode",
    )
    .bind(dataset)
    .bind(data.process)
    .fetch_all(pool)
    .await?;
    let mut fields = Vec::new();
    let mut lines = Vec::new();
    let mut same_wp = 0;
    let mut same_ml = 0;
    for row in rows {
        let result: i64 = row.try_get("id")?;
        let code: String = row.try_get("perangkat_kode")?;
        let manual: Option<String> = row.try_get("kategori")?;
        let suffix = if manual.is_some() {
            " · sudah dicatat"
        } else {
            ""
        };
        fields.push(view!{<option value=result.to_string()>{format!("{code} · #{result}{suffix}")}</option>});
        let Some(manual) = manual else { continue };
        let sample = data
            .samples
            .iter()
            .find(|s| s.result == result)
            .ok_or(AuthError::Internal)?;
        let target = data.labels[sample.class].clone();
        let pred = model.labels[model.predict(&sample.values).map_err(AuthError::Invalid)?].clone();
        let group = if stats.test.contains(&result) {
            "Uji"
        } else {
            "Latih"
        };
        same_wp += usize::from(target == manual);
        same_ml += usize::from(pred == manual);
        let note: String = row.try_get("catatan")?;
        let reference: String = row.try_get("referensi")?;
        lines.push(view! {
            <tr>
                <th scope="row">{code}<small>{format!("{group} · #{result}")}</small></th>
                <td>{manual.clone()}{admin.then(||view!{<small>{reference}</small>})}</td>
                <td>{target.clone()}{(target!=manual).then(||view!{<small>"Berbeda"</small>})}</td>
                <td>{pred.clone()}{(pred!=manual).then(||view!{<small>"Berbeda"</small>})}</td>
                <td>{if note.is_empty(){"—".to_owned()}else{note}}</td>
            </tr>
        });
    }
    let n = lines.len();
    let labels = data
        .labels
        .iter()
        .map(|s| view! {<option value=s.clone()>{s.clone()}</option>})
        .collect_view();
    Ok(view! {
        <section id="pembanding">
            <h2>"Pembandingan narasumber"</h2>
            <p role="status">{if n<10{format!("{n} perangkat dicatat. Tambahkan minimal {} lagi.",10-n)}
                else{format!("{n} perangkat dicatat. Minimum 10 terpenuhi.")}}</p>
            {(n>0).then(||view!{
                <p>{format!("WP cocok pada {same_wp} dari {n}. Prediksi cocok pada {same_ml} dari {n}.")}</p>
                <p>"Ringkasan ini mencakup semua keputusan yang dicatat, termasuk perangkat pada data latih. Akurasi uji dihitung terpisah di atas."</p>
                <div class="wp-table" role="region" aria-labelledby="manual" tabindex="0">
                    <table><caption id="manual">"Keputusan per perangkat"</caption>
                    <thead><tr><th scope="col">"Perangkat"</th><th scope="col">"Narasumber"</th><th scope="col">"WP"</th>
                    <th scope="col">"Prediksi"</th><th scope="col">"Catatan"</th></tr></thead>
                    <tbody>{lines}</tbody></table>
                </div>
            })}
            {admin.then(||view!{
                <form class="access-form ml-form" aria-label="Catat keputusan manual" method="post" action=format!("/evaluasi/{id}/pembanding")>
                    <h3>"Catat keputusan manual"</h3>
                    <p>"Gunakan keputusan asli narasumber. Memilih perangkat yang sudah dicatat mengganti catatan untuk seluruh eksperimen dataset ini."</p>
                    <label for="hasil">"Perangkat dan ID hasil WP"</label>
                    <select name="hasil" id="hasil" required><option value="">"Pilih perangkat"</option>{fields}</select>
                    <label for="kategori">"Kategori menurut narasumber"</label>
                    <select name="kategori" id="kategori" required><option value="">"Pilih kategori"</option>{labels}</select>
                    <label for="referensi">"Referensi keputusan"</label>
                    <input id="referensi" name="referensi" maxlength="200" required aria-describedby="privasi"/>
                    <small id="privasi">"Gunakan kode sumber tanpa data kontak pribadi."</small>
                    <label for="catatan">"Alasan perbedaan yang dikonfirmasi (opsional)"</label>
                    <textarea rows="2" name="catatan" id="catatan" maxlength="500"></textarea>
                    <button>{icon("save")}"Simpan pembanding"</button>
                </form>
            })}
        </section>
    })
}
