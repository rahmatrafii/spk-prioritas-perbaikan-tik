use sqlx::{PgConnection, PgPool, Postgres, Transaction};

use super::{AuthError, Item, Scale};

// Serialisasi pengalokasian nomor dan pergantian versi aktif antar-Admin.
pub(super) async fn version_tx(pool: &PgPool) -> Result<Transaction<'_, Postgres>, AuthError> {
    let mut tx = pool.begin().await?;
    sqlx::query("LOCK TABLE versi_kriteria IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

pub(super) async fn draft(conn: &mut PgConnection, id: i64) -> Result<(), AuthError> {
    let state: Option<String> =
        sqlx::query_scalar("SELECT status FROM versi_kriteria WHERE id=$1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *conn)
            .await?;
    match state.as_deref() {
        None => return Err(AuthError::NotFound),
        Some("draft") => {}
        _ => {
            return Err(AuthError::Conflict(
                "Versi ini sudah dikunci. Salin ke draf baru untuk mengubahnya.",
            ));
        }
    }
    let used: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM penilaian WHERE versi_id=$1)
             OR EXISTS(SELECT 1 FROM proses_wp WHERE versi_id=$1)",
    )
    .bind(id)
    .fetch_one(conn)
    .await?;
    if used {
        return Err(AuthError::Conflict(
            "Draf sudah dirujuk oleh penilaian atau perhitungan WP.",
        ));
    }
    Ok(())
}

pub(super) async fn create(
    pool: &PgPool,
    user: i64,
    name: &str,
    source: Option<i64>,
) -> Result<i64, AuthError> {
    let mut tx = version_tx(pool).await?;
    if let Some(id) = source {
        let found: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM versi_kriteria WHERE id=$1 AND status<>'draft')",
        )
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if !found {
            return Err(AuthError::Invalid(
                "Pilih versi aktif atau versi terdahulu untuk disalin.",
            ));
        }
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO versi_kriteria(nama,nomor,dibuat_oleh)
         SELECT $1,COALESCE(MAX(nomor),0)+1,$2 FROM versi_kriteria RETURNING id",
    )
    .bind(name)
    .bind(user)
    .fetch_one(&mut *tx)
    .await?;
    if let Some(source) = source {
        sqlx::query(
            "INSERT INTO konfigurasi_kriteria(versi_id,kriteria_id,nama_tampil,jenis,bobot,urutan)
             SELECT $1,kriteria_id,nama_tampil,jenis,bobot,urutan FROM konfigurasi_kriteria
             WHERE versi_id=$2 ORDER BY urutan",
        )
        .bind(id)
        .bind(source)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO skala_penilaian(konfigurasi_id,kode,label,nilai_numerik)
             SELECT baru.id,s.kode,s.label,s.nilai_numerik FROM skala_penilaian s
             JOIN konfigurasi_kriteria lama ON lama.id=s.konfigurasi_id
             JOIN konfigurasi_kriteria baru ON baru.kriteria_id=lama.kriteria_id
             WHERE baru.versi_id=$1 AND lama.versi_id=$2 ORDER BY s.id",
        )
        .bind(id)
        .bind(source)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(id)
}

pub(super) async fn items(conn: &mut PgConnection, version: i64) -> Result<Vec<Item>, AuthError> {
    let rows = sqlx::query_as::<
        _,
        (
            i64,
            String,
            String,
            String,
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        ),
    >(
        "SELECT c.id,k.kode,c.nama_tampil,c.jenis,c.bobot::text,c.urutan::text,
                s.kode,s.label,s.nilai_numerik::text
         FROM konfigurasi_kriteria c JOIN kriteria k ON k.id=c.kriteria_id
         LEFT JOIN skala_penilaian s ON s.konfigurasi_id=c.id
         WHERE c.versi_id=$1 ORDER BY c.urutan,s.id",
    )
    .bind(version)
    .fetch_all(conn)
    .await?;
    let mut result: Vec<Item> = Vec::new();
    for (id, code, name, kind, weight, order, sc, label, value) in rows {
        if result.last().is_none_or(|it| it.id != id) {
            result.push(Item {
                id,
                code,
                name,
                kind,
                weight,
                order,
                scales: Vec::new(),
            });
        }
        if let (Some(item), Some(code), Some(label), Some(value)) =
            (result.last_mut(), sc, label, value)
        {
            item.scales.push(Scale { code, label, value });
        }
    }
    Ok(result)
}

pub(super) async fn write_item(
    conn: &mut PgConnection,
    version: i64,
    item: &Item,
) -> Result<(), AuthError> {
    // Nama tampilan milik versi. Jangan mengganti nama master saat kode dipakai ulang.
    sqlx::query("INSERT INTO kriteria(kode,nama) VALUES($1,$2) ON CONFLICT(kode) DO NOTHING")
        .bind(&item.code)
        .bind(&item.name)
        .execute(&mut *conn)
        .await?;
    let query = if item.id == 0 {
        sqlx::query_scalar(
            "INSERT INTO konfigurasi_kriteria(versi_id,kriteria_id,nama_tampil,jenis,bobot,urutan)
             SELECT $1,id,$3,$4,$5::text::numeric,$6::text::integer FROM kriteria WHERE kode=$2 RETURNING id"
        )
    } else {
        sqlx::query_scalar(
            "UPDATE konfigurasi_kriteria SET kriteria_id=(SELECT id FROM kriteria WHERE kode=$3),
             nama_tampil=$4,jenis=$5,bobot=$6::text::numeric,urutan=$7::text::integer
             WHERE id=$1 AND versi_id=$2 RETURNING id",
        )
        .bind(item.id)
    };
    let config: i64 = match query
        .bind(version)
        .bind(&item.code)
        .bind(&item.name)
        .bind(&item.kind)
        .bind(&item.weight)
        .bind(&item.order)
        .fetch_optional(&mut *conn)
        .await
    {
        Ok(Some(id)) => id,
        Ok(None) => return Err(AuthError::NotFound),
        Err(sqlx::Error::Database(ref db)) if db.is_unique_violation() => {
            return Err(AuthError::Conflict(
                "Kode atau urutan sudah digunakan dalam versi ini.",
            ));
        }
        Err(e) => return Err(e.into()),
    };
    if item.id != 0 {
        sqlx::query("DELETE FROM skala_penilaian WHERE konfigurasi_id=$1")
            .bind(config)
            .execute(&mut *conn)
            .await?;
    }
    for scale in &item.scales {
        sqlx::query(
            "INSERT INTO skala_penilaian(konfigurasi_id,kode,label,nilai_numerik)
             VALUES($1,$2,$3,$4::text::numeric)",
        )
        .bind(config)
        .bind(&scale.code)
        .bind(&scale.label)
        .bind(&scale.value)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}
