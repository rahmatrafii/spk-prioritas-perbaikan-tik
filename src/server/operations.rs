use axum::Router;
use sqlx::PgPool;

use super::auth::AuthError;

mod assessments;
mod criteria;
mod inventory;

pub async fn seed_demo(pool: &PgPool) -> Result<(), AuthError> {
    let mut tx = pool.begin().await?;
    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM pengguna WHERE username='demo-admin'")
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AuthError::Invalid("Buat akun demo terlebih dahulu."))?;
    // Jangan mengaktifkan ulang versi contoh atau menimpa versi pilihan Admin.
    let version_id: Option<i64> = sqlx::query_scalar(
        "INSERT INTO versi_kriteria(nama,nomor,status,dibuat_oleh)
         VALUES('UJI SINTESIS: Versi Alda',9001,'aktif',$1)
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(admin_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(version_id) = version_id else {
        tx.rollback().await?;
        println!("Versi aktif atau versi 9001 sudah ada. Data contoh tidak diubah.");
        return Ok(());
    };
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

    let evaluator_id: i64 =
        sqlx::query_scalar("SELECT id FROM pengguna WHERE username='demo-penilai'")
            .fetch_optional(&mut *tx)
            .await?
            .unwrap_or(admin_id);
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
        .unwrap_or(0);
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
    inventory::routes()
        .merge(criteria::routes())
        .merge(assessments::routes())
}
