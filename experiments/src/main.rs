//! Local training only. Access requires credentials for the project database.
use lab_experiments::{Dataset, train::train};
use sqlx::postgres::PgPoolOptions;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{env, error::Error, fs, path::Path};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    if let Err(error) = dotenvy::dotenv()
        && !error.not_found()
    {
        return Err(error.into());
    }
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [id, seed] = args.as_slice() else {
        return Err(
            "Gunakan latih <ID dataset> <seed>. Terbitkan dataset dari laporan WP terlebih dahulu."
                .into(),
        );
    };
    let id: i64 = id.parse()?;
    let seed: i64 = seed.parse()?;
    if id <= 0 || !(0..=999).contains(&seed) {
        return Err("Gunakan ID dataset positif dan seed dari tiga digit terakhir NIM.".into());
    }
    let pool = PgPoolOptions::new()
        .max_connections(1)
        .connect(&env::var("DATABASE_URL")?)
        .await?;
    let (json, process, rule, version): (String, i64, i64, i64) = sqlx::query_as(
        "SELECT d.isi::text,d.proses_id,d.aturan_id,a.versi_id FROM dataset_ml d
         JOIN aturan_label a ON a.id=d.aturan_id WHERE d.id=$1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await?
    .ok_or("Dataset belum diterbitkan.")?;
    let data: Dataset = serde_json::from_str(&json)?;
    if (data.process, data.rule, data.version) != (process, rule, version) {
        return Err("Sumber dataset tidak cocok.".into());
    }
    let runs = train(&data, seed as u64)?;
    let mut tx = pool.begin().await?;
    let batch: i64 =
        sqlx::query_scalar("INSERT INTO pelatihan(dataset_id,seed) VALUES($1,$2) RETURNING id")
            .bind(id)
            .bind(seed)
            .fetch_one(&mut *tx)
            .await?;
    let mut outputs = vec![];
    for run in runs {
        let stats = serde_json::to_string(&run.evaluation)?;
        let model = serde_json::to_string(&run.model)?;
        let experiment: i64 = sqlx::query_scalar(
            "INSERT INTO eksperimen_ml(pelatihan_id,model,split,evaluasi,artefak)
             VALUES($1,$2,$3,$4::text::jsonb,$5::text::jsonb) RETURNING id",
        )
        .bind(batch)
        .bind(run.name)
        .bind(run.split)
        .bind(&stats)
        .bind(&model)
        .fetch_one(&mut *tx)
        .await?;
        outputs.push((experiment, model, stats));
        println!(
            "#{} {} {}:{} · akurasi {:.4} · macro-F1 {:.4}",
            experiment,
            run.name,
            run.split,
            100 - run.split,
            run.evaluation.accuracy,
            run.evaluation.macro_f1
        );
    }
    tx.commit().await?;
    println!(
        "Pelatihan #{batch} tersimpan di database. Tinjau hasil di /evaluasi sebelum memilih model."
    );
    // Identical numeric IDs can occur in different databases. Never reuse an export directory.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("artifacts");
    fs::create_dir_all(&root)?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = root.join(format!("pelatihan-{batch}-{stamp}"));
    fs::create_dir(&dir)?;
    fs::write(dir.join(format!("dataset-{id}.json")), json)?;
    let source = serde_json::json!({
        "dataset":id, "seed":seed, "proses":process, "aturan":rule,
        "versi":version, "pelatihan":batch
    });
    fs::write(dir.join("sumber.json"), source.to_string())?;
    for (experiment, model, stats) in outputs {
        fs::write(dir.join(format!("model-{experiment}.json")), model)?;
        fs::write(dir.join(format!("evaluasi-{experiment}.json")), stats)?;
    }
    println!("Salinan privat tersimpan di {}", dir.display());
    Ok(())
}
