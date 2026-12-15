use std::collections::{HashMap, HashSet};

use sqlx::{PgConnection, PgPool, Row, postgres::PgRow};

use crate::weighted_product::{self, Alternative, Criterion, Direction, positive_finite};

use super::super::auth::SessionUser;

pub(super) type Version = (i64, i32, String);

pub(super) struct Assessment {
    pub id: i64,
    pub device_id: i64,
    pub version_id: i64,
    pub status: String,
    pub code: String,
    pub name: String,
    pub location: String,
    pub date: String,
}

pub(super) struct Process {
    pub rule: Option<i64>,
    pub id: i64,
    pub version_id: i64,
    pub version_number: i32,
    pub version_name: String,
    pub actor: String,
    pub time: String,
    pub count: i64,
}

pub(super) struct ReportCriterion {
    pub config_id: i64,
    pub code: String,
    pub name: String,
    pub kind: String,
    pub weight: String,
    pub normalized_weight: f64,
}

pub(super) struct ResultRow {
    pub id: i64,
    pub assessment_id: i64,
    pub device_id: i64,
    pub code: String,
    pub name: String,
    pub date: String,
    pub s: f64,
    pub v: f64,
    pub rank: i32,
    pub category: Option<String>,
    pub values: Vec<ReportValue>,
}

pub(super) struct ReportValue {
    pub number: String,
    pub scale_code: String,
    pub scale_label: String,
}

pub(super) struct Report {
    pub process: Process,
    pub criteria: Vec<ReportCriterion>,
    pub results: Vec<ResultRow>,
}

pub(super) enum RunError {
    Invalid(String),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for RunError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error)
    }
}

struct SourceCriterion {
    id: i64,
    code: String,
    kind: String,
    weight: String,
}

pub(super) async fn versions(pool: &PgPool) -> Result<Vec<Version>, sqlx::Error> {
    sqlx::query_as(
        "SELECT v.id, v.nomor, v.nama FROM versi_kriteria v
         WHERE EXISTS (SELECT 1 FROM penilaian p WHERE p.versi_id=v.id AND p.status='final')
         ORDER BY (v.status='aktif') DESC, v.nomor DESC",
    )
    .fetch_all(pool)
    .await
}

async fn assessments(
    conn: &mut PgConnection,
    version: i64,
    ids: Option<&[i64]>,
) -> Result<Vec<Assessment>, sqlx::Error> {
    sqlx::query(
        "SELECT p.id, p.perangkat_id, p.versi_id, p.status,
                to_char(p.tanggal_pemeriksaan, 'YYYY-MM-DD') AS tanggal,
                d.kode, d.nama, l.nama AS lokasi
         FROM penilaian p JOIN perangkat d ON d.id=p.perangkat_id JOIN lokasi l ON l.id=d.lokasi_id
         WHERE CASE WHEN $2::bigint[] IS NULL THEN p.versi_id=$1 AND p.status='final'
                    ELSE p.id=ANY($2) END
         ORDER BY d.kode, p.tanggal_pemeriksaan DESC, p.id DESC",
    )
    .bind(version)
    .bind(ids)
    .try_map(|row: PgRow| {
        Ok(Assessment {
            id: row.try_get("id")?,
            device_id: row.try_get("perangkat_id")?,
            version_id: row.try_get("versi_id")?,
            status: row.try_get("status")?,
            code: row.try_get("kode")?,
            name: row.try_get("nama")?,
            location: row.try_get("lokasi")?,
            date: row.try_get("tanggal")?,
        })
    })
    .fetch_all(conn)
    .await
}

async fn criteria(
    conn: &mut PgConnection,
    version: i64,
) -> Result<Vec<SourceCriterion>, sqlx::Error> {
    sqlx::query(
        "SELECT c.id, k.kode, c.jenis, c.bobot::text AS bobot
         FROM konfigurasi_kriteria c JOIN kriteria k ON k.id=c.kriteria_id
         WHERE c.versi_id=$1 ORDER BY c.urutan",
    )
    .bind(version)
    .try_map(|row: PgRow| {
        Ok(SourceCriterion {
            id: row.try_get("id")?,
            code: row.try_get("kode")?,
            kind: row.try_get("jenis")?,
            weight: row.try_get("bobot")?,
        })
    })
    .fetch_all(conn)
    .await
}

async fn source_values(
    conn: &mut PgConnection,
    ids: &[i64],
) -> Result<HashMap<i64, HashMap<i64, String>>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (i64, i64, Option<String>)>(
        "SELECT n.penilaian_id, n.konfigurasi_id, s.nilai_numerik::text
         FROM nilai_penilaian n LEFT JOIN skala_penilaian s
         ON s.id=n.skala_id AND s.konfigurasi_id=n.konfigurasi_id
         WHERE n.penilaian_id=ANY($1)",
    )
    .bind(ids)
    .fetch_all(conn)
    .await?;
    let mut by_assessment = HashMap::<_, HashMap<_, _>>::new();
    for (assessment, config, value) in rows {
        by_assessment
            .entry(assessment)
            .or_default()
            .insert(config, value.unwrap_or_default());
    }
    Ok(by_assessment)
}

fn positive_number(value: &str) -> Option<f64> {
    value.parse().ok().filter(|&number| positive_finite(number))
}

fn calculation_criteria(criteria: &[SourceCriterion]) -> Result<Vec<Criterion>, String> {
    if criteria.is_empty() {
        return Err("Versi ini belum mempunyai kriteria.".into());
    }
    criteria
        .iter()
        .map(|criterion| {
            let weight = positive_number(&criterion.weight).ok_or_else(|| {
                format!(
                    "Periksa bobot kriteria {}. Bobot harus positif dan terhingga.",
                    criterion.code
                )
            })?;
            let direction = match criterion.kind.as_str() {
                "benefit" => Direction::Benefit,
                "cost" => Direction::Cost,
                _ => return Err(format!("Periksa jenis kriteria {}.", criterion.code)),
            };
            Ok(Criterion { weight, direction })
        })
        .collect()
}

fn values_in_order(
    assessment: &Assessment,
    criteria: &[SourceCriterion],
    values: Option<&HashMap<i64, String>>,
) -> Result<Vec<f64>, String> {
    let identify = || format!("Penilaian #{} ({})", assessment.id, assessment.code);
    let values = values
        .filter(|values| values.len() == criteria.len())
        .ok_or_else(|| {
            format!(
                "{} harus memiliki satu nilai untuk setiap kriteria pada versi ini.",
                identify()
            )
        })?;
    criteria.iter().map(|criterion| {
        values.get(&criterion.id).and_then(|value| positive_number(value)).ok_or_else(|| {
            format!("{} memiliki nilai yang kosong atau tidak sesuai skala pada kriteria {}. Nilai harus positif dan terhingga.", identify(), criterion.code)
        })
    }).collect()
}

pub(super) async fn candidates(
    pool: &PgPool,
    version: i64,
) -> Result<(Vec<Assessment>, Option<String>), sqlx::Error> {
    let mut conn = pool.acquire().await?;
    let criteria = criteria(&mut conn, version).await?;
    if let Err(error) = calculation_criteria(&criteria) {
        return Ok((Vec::new(), Some(error)));
    }
    let assessments = assessments(&mut conn, version, None).await?;
    let ids: Vec<_> = assessments.iter().map(|assessment| assessment.id).collect();
    let values = source_values(&mut conn, &ids).await?;
    let complete = assessments
        .into_iter()
        .filter(|assessment| {
            values_in_order(assessment, &criteria, values.get(&assessment.id)).is_ok()
        })
        .collect();
    Ok((complete, None))
}

pub(super) async fn run(
    pool: &PgPool,
    user: &SessionUser,
    version: i64,
    ids: &[i64],
) -> Result<i64, RunError> {
    use RunError::Invalid;

    if ids.len() < 2 {
        return Err(Invalid(
            "Pilih minimal dua penilaian dari perangkat berbeda.".into(),
        ));
    }
    if ids.iter().copied().collect::<HashSet<_>>().len() != ids.len() {
        return Err(Invalid("Pilih setiap penilaian satu kali.".into()));
    }

    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ")
        .execute(&mut *tx)
        .await?;
    let assessments = assessments(&mut tx, version, Some(ids)).await?;
    if assessments.len() != ids.len() {
        return Err(Invalid(
            "Salah satu penilaian tidak ditemukan. Muat ulang pilihan penilaian.".into(),
        ));
    }
    let mut devices = HashSet::new();
    for assessment in &assessments {
        if assessment.status != "final" {
            return Err(Invalid(format!(
                "Penilaian #{} ({}) masih draf. Finalisasi dahulu.",
                assessment.id, assessment.code
            )));
        }
        if assessment.version_id != version {
            return Err(Invalid(
                "Semua penilaian harus berasal dari versi kriteria yang dipilih.".into(),
            ));
        }
        if !devices.insert(assessment.device_id) {
            return Err(Invalid(format!(
                "Perangkat {} dipilih lebih dari sekali. Pilih satu penilaian per perangkat.",
                assessment.code
            )));
        }
    }

    let criteria = criteria(&mut tx, version).await?;
    let calculation_criteria = calculation_criteria(&criteria).map_err(Invalid)?;
    let values = source_values(&mut tx, ids).await?;
    let alternatives = assessments
        .iter()
        .map(|assessment| {
            Ok(Alternative {
                device_id: assessment.device_id,
                values: values_in_order(assessment, &criteria, values.get(&assessment.id))
                    .map_err(Invalid)?,
            })
        })
        .collect::<Result<Vec<_>, RunError>>()?;
    let calculation = weighted_product::calculate(&calculation_criteria, &alternatives).map_err(|error| {
        let message = match error {
            weighted_product::Error::InvalidWeights => "Bobot tidak dapat dinormalisasi. Periksa rentang bobot versi kriteria.",
            _ => "Skor WP tidak dapat direpresentasikan. Periksa rentang bobot dan nilai skalanya.",
        };
        Invalid(message.into())
    })?;

    // The writes copy the same source snapshot that was validated and scored above.
    let process_id: i64 = sqlx::query_scalar(
        "INSERT INTO proses_wp (versi_id, versi_nomor, versi_nama, pelaksana_id, pelaksana_nama)
         SELECT id, nomor, nama, $2, $3 FROM versi_kriteria WHERE id=$1 RETURNING id",
    )
    .bind(version)
    .bind(user.id)
    .bind(&user.name)
    .fetch_one(&mut *tx)
    .await?;

    let configs: Vec<_> = criteria.iter().map(|criterion| criterion.id).collect();
    sqlx::query(
        "INSERT INTO kriteria_proses_wp
         (proses_id, konfigurasi_id, kriteria_id, kode, nama, jenis, urutan, bobot, bobot_normal)
         SELECT $1, c.id, k.id, k.kode, c.nama_tampil, c.jenis, c.urutan, c.bobot, w.bobot_normal
         FROM UNNEST($2::bigint[], $3::double precision[]) AS w(konfigurasi_id, bobot_normal)
         JOIN konfigurasi_kriteria c ON c.id=w.konfigurasi_id JOIN kriteria k ON k.id=c.kriteria_id",
    )
    .bind(process_id)
    .bind(configs)
    .bind(&calculation.normalized_weights)
    .execute(&mut *tx)
    .await?;

    let ordered_ids: Vec<_> = calculation
        .scores
        .iter()
        .map(|score| assessments[score.alternative_index].id)
        .collect();
    let s: Vec<_> = calculation.scores.iter().map(|score| score.s).collect();
    let v: Vec<_> = calculation.scores.iter().map(|score| score.v).collect();
    let ranks: Vec<_> = calculation.scores.iter().map(|score| score.rank).collect();
    sqlx::query(
        "INSERT INTO hasil_wp (proses_id, penilaian_id, perangkat_id, perangkat_kode, perangkat_nama,
                              tanggal_pemeriksaan, s, v, peringkat)
         SELECT $1, p.id, d.id, d.kode, d.nama, p.tanggal_pemeriksaan, w.s, w.v, w.peringkat
         FROM UNNEST($2::bigint[], $3::double precision[], $4::double precision[], $5::integer[])
              AS w(penilaian_id, s, v, peringkat)
         JOIN penilaian p ON p.id=w.penilaian_id JOIN perangkat d ON d.id=p.perangkat_id",
    )
    .bind(process_id)
    .bind(ordered_ids)
    .bind(s)
    .bind(v)
    .bind(ranks)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO nilai_hasil_wp (proses_id, hasil_id, konfigurasi_id, skala_id, skala_kode, skala_label, nilai)
         SELECT h.proses_id, h.id, n.konfigurasi_id, s.id, s.kode, s.label, s.nilai_numerik
         FROM hasil_wp h JOIN nilai_penilaian n ON n.penilaian_id=h.penilaian_id
         JOIN skala_penilaian s ON s.id=n.skala_id AND s.konfigurasi_id=n.konfigurasi_id
         WHERE h.proses_id=$1",
    )
    .bind(process_id)
    .execute(&mut *tx)
    .await?;

    super::super::learning::label_process(&mut tx, process_id, version).await?;
    tx.commit().await?;
    Ok(process_id)
}

const PROCESS_SELECT: &str =
    "SELECT p.id, p.aturan_id, p.versi_id, p.versi_nomor, p.versi_nama, p.pelaksana_nama,
       to_char(p.dihitung_pada AT TIME ZONE 'UTC', 'YYYY-MM-DD HH24:MI:SS') AS waktu,
       (SELECT count(*) FROM hasil_wp h WHERE h.proses_id=p.id) AS jumlah FROM proses_wp p
       WHERE $1::bigint IS NULL OR p.id=$1 ORDER BY p.dihitung_pada DESC, p.id DESC";

fn process_row(row: PgRow) -> Result<Process, sqlx::Error> {
    Ok(Process {
        rule: row.try_get("aturan_id")?,
        id: row.try_get("id")?,
        version_id: row.try_get("versi_id")?,
        version_number: row.try_get("versi_nomor")?,
        version_name: row.try_get("versi_nama")?,
        actor: row.try_get("pelaksana_nama")?,
        time: row.try_get("waktu")?,
        count: row.try_get("jumlah")?,
    })
}

pub(super) async fn history(pool: &PgPool) -> Result<Vec<Process>, sqlx::Error> {
    sqlx::query(PROCESS_SELECT)
        .bind(None::<i64>)
        .try_map(process_row)
        .fetch_all(pool)
        .await
}

pub(super) async fn report(pool: &PgPool, id: i64) -> Result<Option<Report>, sqlx::Error> {
    let Some(process) = sqlx::query(PROCESS_SELECT)
        .bind(id)
        .try_map(process_row)
        .fetch_optional(pool)
        .await?
    else {
        return Ok(None);
    };

    let criteria = sqlx::query(
        "SELECT konfigurasi_id, kode, nama, jenis, bobot::text AS bobot, bobot_normal
         FROM kriteria_proses_wp WHERE proses_id=$1 ORDER BY urutan",
    )
    .bind(id)
    .try_map(|row: PgRow| {
        Ok(ReportCriterion {
            config_id: row.try_get("konfigurasi_id")?,
            code: row.try_get("kode")?,
            name: row.try_get("nama")?,
            kind: row.try_get("jenis")?,
            weight: row.try_get("bobot")?,
            normalized_weight: row.try_get("bobot_normal")?,
        })
    })
    .fetch_all(pool)
    .await?;

    let mut results = sqlx::query(
        "SELECT id, penilaian_id, perangkat_id, perangkat_kode, perangkat_nama,
                to_char(tanggal_pemeriksaan, 'YYYY-MM-DD') AS tanggal, s, v, peringkat,
                COALESCE(l.kategori,h.kategori) AS kategori
         FROM hasil_wp h LEFT JOIN label_hasil_wp l ON l.hasil_id=h.id AND l.aturan_id=$2
         WHERE proses_id=$1 ORDER BY peringkat, perangkat_id",
    )
    .bind(id)
    .bind(process.rule)
    .try_map(|row: PgRow| {
        Ok(ResultRow {
            id: row.try_get("id")?,
            assessment_id: row.try_get("penilaian_id")?,
            device_id: row.try_get("perangkat_id")?,
            code: row.try_get("perangkat_kode")?,
            name: row.try_get("perangkat_nama")?,
            date: row.try_get("tanggal")?,
            s: row.try_get("s")?,
            v: row.try_get("v")?,
            rank: row.try_get("peringkat")?,
            category: row.try_get("kategori")?,
            values: Vec::new(),
        })
    })
    .fetch_all(pool)
    .await?;

    let values = sqlx::query_as::<_, (i64, i64, String, String, String)>(
        "SELECT hasil_id, konfigurasi_id, nilai::text, skala_kode, skala_label
         FROM nilai_hasil_wp WHERE proses_id=$1",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    let mut values: HashMap<_, _> = values
        .into_iter()
        .map(|(result, config, number, scale_code, scale_label)| {
            (
                (result, config),
                ReportValue {
                    number,
                    scale_code,
                    scale_label,
                },
            )
        })
        .collect();
    for result in &mut results {
        for criterion in &criteria {
            let value = values
                .remove(&(result.id, criterion.config_id))
                .ok_or(sqlx::Error::RowNotFound)?;
            result.values.push(value);
        }
    }
    Ok(Some(Report {
        process,
        criteria,
        results,
    }))
}
