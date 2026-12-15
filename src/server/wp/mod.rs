use crate::{icons::icon, server::ui::workspace};
mod data;

use std::collections::{HashMap, HashSet};

use axum::{
    Extension, Form, Router,
    extract::{Path, Query},
    http::{StatusCode, header},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use leptos::prelude::*;
use serde::Deserialize;
use sqlx::PgPool;

use super::auth::{Access, AuthError, SameOrigin, SessionUser, page_error, protected_page};
use data::{Report, RunError};

pub fn routes<S: Clone + Send + Sync + 'static>() -> Router<S> {
    Router::new()
        .route("/hasil-wp", get(history_page))
        .route("/hasil-wp/hitung", get(run_page).post(run_wp))
        .route("/hasil-wp/{id}", get(report_page))
        .route("/hasil-wp/{id}/cetak", get(print_page))
        .route("/hasil-wp/{id}/csv", get(download_csv))
}

async fn history_page(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
) -> Response {
    let user = match user.and_then(|user| user.require(Access::ReadResults).map(|()| user)) {
        Ok(user) => user,
        Err(error) => return page_error(error),
    };
    let history = match data::history(&pool).await {
        Ok(history) => history,
        Err(error) => return page_error(error.into()),
    };
    let empty = history.is_empty();
    let entries = history.into_iter().map(|process| view! {
        <li class="wp-history">
            <span class="chip-icon">{icon("file-text")}</span>
            <div><strong>"Proses #"{process.id}</strong><p>{process.time}" UTC · "{process.count}" alternatif"</p></div>
            <p>"Versi "{process.version_number}" · "{process.version_name}</p>
            <a class="row-link" href=format!("/hasil-wp/{}", process.id) aria-label=format!("Buka proses #{}",process.id)>"Buka"{icon("chevron-right")}</a>
        </li>
    }).collect_view();
    workspace(
        &user,
        "/hasil-wp",
        "Hasil WP",
        StatusCode::OK,
        view! {
            <div class="heading"><div><h1>"Hasil WP"</h1><p>"Buka peringkat, bobot dan laporan dari setiap perhitungan."</p></div>
            {user.require(Access::RunWeightedProduct).is_ok().then(|| view! {
                <a class="access-button" href="/hasil-wp/hitung">{icon("calculator")}"Hitung Weighted Product"</a>
            })}
            </div><h2>"Riwayat proses"</h2>
            {empty.then(|| view! { <p role="status">"Belum ada proses WP yang tersimpan."</p> })}
            {(!empty).then(|| view! { <ul class="access-list">{entries}</ul> })}
        },
    )
}

#[derive(Deserialize)]
struct VersionQuery {
    versi: Option<i64>,
}

async fn run_page(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Query(query): Query<VersionQuery>,
) -> Response {
    let user = match user.and_then(|u| u.require(Access::RunWeightedProduct).map(|()| u)) {
        Ok(u) => u,
        Err(e) => return page_error(e),
    };
    selection_page(&user, &pool, query.versi, &[], None).await
}

async fn selection_page(
    user: &SessionUser,
    pool: &PgPool,
    requested_version: Option<i64>,
    checked: &[i64],
    error: Option<String>,
) -> Response {
    let versions = match data::versions(pool).await {
        Ok(versions) => versions,
        Err(error) => return page_error(error.into()),
    };
    let unavailable = requested_version.is_some_and(|id| !versions.iter().any(|v| v.0 == id));
    let error = error.or_else(|| {
        unavailable.then(|| {
            "Versi yang dipilih belum memiliki penilaian final. Pilih versi yang tersedia.".into()
        })
    });
    let version = requested_version
        .filter(|_| !unavailable)
        .or_else(|| versions.first().map(|v| v.0));
    let (assessments, config_error) = match version {
        Some(version) => match data::candidates(pool, version).await {
            Ok(result) => result,
            Err(error) => return page_error(error.into()),
        },
        None => (Vec::new(), None),
    };
    let devices: HashSet<_> = assessments
        .iter()
        .map(|assessment| assessment.device_id)
        .collect();
    let can_run = devices.len() >= 2;
    let status = if error.is_some() {
        StatusCode::UNPROCESSABLE_ENTITY
    } else {
        StatusCode::OK
    };
    let options = versions
        .into_iter()
        .map(|(id, number, name)| {
            let selected = Some(id) == version;
            view! {
                <option value=id.to_string() selected=selected>"Versi "{number}" · "{name}</option>
            }
        })
        .collect_view();
    let checkboxes = assessments.into_iter().map(|assessment| view! {
        <label class="wp-choice">
            <input type="checkbox" name="penilaian" value=assessment.id.to_string()
                checked=checked.contains(&assessment.id)/>
            <span>
                <strong>{assessment.code}" · "{assessment.name}</strong>
                <small>"Penilaian #"{assessment.id}" · "{assessment.date}" · "{assessment.location}</small>
            </span>
        </label>
    }).collect_view();
    workspace(
        user,
        "/hasil-wp",
        "Hitung Weighted Product",
        status,
        view! {
            <p class="access-nav"><a href="/hasil-wp">{icon("arrow-left")}"Kembali ke hasil WP"</a></p>
            <h1>"Hitung Weighted Product"</h1>
            {error.map(|message| view! { <p class="access-error" role="alert">{message}</p> })}
            {version.is_none().then(|| view! { <p role="status">"Belum ada penilaian final. "<a href="/penilaian">"Buka penilaian"</a>" untuk memfinalisasi pemeriksaan."</p> })}
            {version.map(|id| view! {
                <form class="access-form wp-filter" method="get" action="/hasil-wp/hitung" aria-label="Saring penilaian final">
                    <label for="wp-version">"Versi kriteria"</label>
                    <select id="wp-version" name="versi">{options}</select>
                    <button type="submit" class="access-secondary">{icon("list-filter")}"Tampilkan penilaian"</button>
                </form>
                {config_error.map(|message| view! { <p class="access-error" role="alert">{message}</p> })}
                {(!can_run).then(|| view! { <p role="status">"Versi ini memerlukan penilaian final lengkap dari minimal dua perangkat berbeda."</p> })}
                {can_run.then(|| view! {
                    <form method="post" action="/hasil-wp/hitung" aria-label="Hitung WP dari pilihan penilaian">
                        <input type="hidden" name="versi" value=id.to_string()/>
                        <fieldset class="wp-selection" aria-describedby="wp-selection-help">
                            <legend>"Penilaian final lengkap"</legend>
                            <p id="wp-selection-help">"Pilih minimal dua perangkat. Gunakan satu penilaian per perangkat."</p>
                            {checkboxes}
                        </fieldset>
                        <button type="submit">{icon("calculator")}"Jalankan perhitungan"</button>
                    </form>
                })}
            })}
        },
    )
}

fn parse_selection(fields: Vec<(String, String)>) -> Result<(i64, Vec<i64>), AuthError> {
    let mut version = None;
    let mut ids = Vec::new();
    let invalid = AuthError::Invalid("Versi atau pilihan penilaian tidak sah.");
    for (name, value) in fields {
        let id = value.parse::<i64>().ok().filter(|&id| id > 0);
        match (name.as_str(), id) {
            ("versi", Some(id)) if version.is_none() => version = Some(id),
            ("penilaian", Some(id)) => ids.push(id),
            _ => return Err(invalid),
        }
    }
    Ok((version.ok_or(invalid)?, ids))
}

async fn run_wp(
    user: SessionUser,
    _origin: SameOrigin,
    Extension(pool): Extension<PgPool>,
    Form(fields): Form<Vec<(String, String)>>,
) -> Result<Response, AuthError> {
    user.require(Access::RunWeightedProduct)?;
    let (version, ids) = parse_selection(fields)?;
    match data::run(&pool, &user, version, &ids).await {
        Ok(id) => Ok(Redirect::to(&format!("/hasil-wp/{id}")).into_response()),
        Err(RunError::Invalid(error)) => {
            Ok(selection_page(&user, &pool, Some(version), &ids, Some(error)).await)
        }
        Err(RunError::Database(error)) => Err(error.into()),
    }
}

async fn report_page(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Response {
    render_report(user, &pool, id, false).await
}

async fn print_page(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Response {
    render_report(user, &pool, id, true).await
}

fn score_text(value: f64) -> String {
    if (0.000001..1_000_000.0).contains(&value) {
        format!("{value:.6}")
    } else {
        format!("{value:.6e}")
    }
}

async fn render_report(
    user: Result<SessionUser, AuthError>,
    pool: &PgPool,
    id: i64,
    printing: bool,
) -> Response {
    let user = match user.and_then(|user| user.require(Access::ReadResults).map(|()| user)) {
        Ok(user) => user,
        Err(error) => return page_error(error),
    };
    let report = match data::report(pool, id).await {
        Ok(Some(report)) => report,
        Ok(None) => {
            return protected_page(
                "Proses WP tidak ditemukan",
                StatusCode::NOT_FOUND,
                view! {
                    <h1>"Proses WP tidak ditemukan"</h1>
                    <p><a href="/hasil-wp">{icon("arrow-left")}"Kembali ke hasil WP"</a></p>
                },
            );
        }
        Err(error) => return page_error(error.into()),
    };
    let can_export = user.require(Access::ExportResults).is_ok();
    let process = report.process;
    let mut rank_counts = HashMap::new();
    for result in &report.results {
        *rank_counts.entry(result.rank).or_insert(0) += 1;
    }
    let ranking = report.results.iter().map(|result| {
        let tied = rank_counts[&result.rank] > 1;
        let category = result.category.as_deref().unwrap_or("Belum dikategorikan").to_owned();
        view! {
            <tr>
                <td>{result.rank}{tied.then(|| view! { <small>"Seri"</small> })}</td>
                <th scope="row">
                    <a href=format!("#nilai-{}", result.id)>{result.code.clone()}</a>
                    <small>{result.name.clone()}</small>
                </th>
                <td class="wp-number">"S "{score_text(result.s)}<br/>"V "{score_text(result.v)}</td>
                <td>{category}</td>
            </tr>
        }
    }).collect_view();
    let weights = report.criteria.iter().map(|criterion| view! {
        <tr>
            <th scope="row">{criterion.name.clone()}<small>{criterion.code.clone()}</small></th>
            <td>{criterion.kind.clone()}</td>
            <td class="wp-number">{criterion.weight.clone()}</td>
            <td class="wp-number">{score_text(criterion.normalized_weight)}</td>
        </tr>
    }).collect_view();
    let assessments = report.results.iter().map(|result| {
        let values = report.criteria.iter().zip(&result.values).map(|(criterion, value)| view! {
            <li>
                <strong>{criterion.name.clone()}</strong>
                <span>{value.number.clone()}" · "{value.scale_label.clone()}" ("{value.scale_code.clone()}")"</span>
            </li>
        }).collect_view();
        view! {
            <section class="wp-assessment" id=format!("nilai-{}", result.id)>
                <h3>{result.code.clone()}" · "{result.name.clone()}</h3>
                <p>"Penilaian #"{result.assessment_id}" · "{result.date.clone()}</p>
                <ul class="wp-values">{values}</ul>
            </section>
        }
    }).collect_view();
    workspace(
        &user,
        "/hasil-wp",
        "Laporan Weighted Product",
        StatusCode::OK,
        view! {
            <article class="wp-report">
                <div class="wp-report-actions">
                    <p class="access-nav"><a href={if printing { format!("/hasil-wp/{id}") } else { "/hasil-wp".into() }}>
                        {icon("arrow-left")}{if printing { "Kembali ke rincian" } else { "Kembali ke hasil WP" }}
                    </a></p>
                    {printing.then(|| view! { <p>"Pilih Cetak di browser atau tekan Ctrl+P (⌘P di Mac)."</p> })}
                    {(!printing).then(|| view! {
                        <div class="wp-buttons">
                            <a class="access-button" href=format!("/hasil-wp/{id}/cetak")>{icon("printer")}"Cetak laporan"</a>
                            {user.require(Access::ManageConfiguration).is_ok().then(||view!{
                                <a class="access-button access-secondary" href=format!("/hasil-wp/{id}/label")>{icon("database")}"Label dan dataset"</a>
                            })}
                            {can_export.then(|| view! {
                                <a class="access-button access-secondary" href=format!("/hasil-wp/{id}/csv")>{icon("download")}"Unduh CSV"</a>
                            })}
                        </div>
                    })}
                </div>
                <header>
                    <h1>"Proses WP #"{id}</h1>
                    <p>"Versi "{process.version_number}" · "{process.version_name}</p>
                    {process.rule.map(|r| view!{<p>{format!("Aturan label #{r} · ambang S")}</p>})}
                    <p>{process.time}" UTC · "{process.actor}" · "{process.count}" alternatif"</p>
                </header>
                <div class="wp-table" tabindex="0" role="region" aria-labelledby="wp-ranking">
                    <table>
                        <caption id="wp-ranking">"Peringkat perangkat"</caption>
                        <thead><tr>
                            <th scope="col">"Peringkat"</th><th scope="col">"Perangkat"</th>
                            <th scope="col">"Skor"</th><th scope="col">"Kategori"</th>
                        </tr></thead>
                        <tbody>{ranking}</tbody>
                    </table>
                </div>
                <div class="wp-table" tabindex="0" role="region" aria-labelledby="wp-weights">
                    <table>
                        <caption id="wp-weights">"Bobot kriteria"</caption>
                        <thead><tr>
                            <th scope="col">"Kriteria"</th><th scope="col">"Jenis"</th>
                            <th scope="col">"Bobot asli"</th><th scope="col">"Bobot normal"</th>
                        </tr></thead>
                        <tbody>{weights}</tbody>
                    </table>
                </div>
                <h2>"Nilai penilaian"</h2>
                <div class="value-grid">{assessments}</div>
            </article>
        },
    )
}

async fn download_csv(
    user: SessionUser,
    Extension(pool): Extension<PgPool>,
    Path(id): Path<i64>,
) -> Result<Response, AuthError> {
    user.require(Access::ExportResults)?;
    let Some(report) = data::report(&pool, id).await? else {
        return Ok((
            StatusCode::NOT_FOUND,
            [(header::CACHE_CONTROL, "no-store")],
            "Proses WP tidak ditemukan.",
        )
            .into_response());
    };
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".into()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"hasil-wp-{id}.csv\""),
            ),
            (header::CACHE_CONTROL, "no-store".into()),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff".into()),
        ],
        csv(&report),
    )
        .into_response())
}

fn csv_row(csv: &mut String, fields: &[String]) {
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            csv.push(',');
        }
        csv.push('"');
        // Quoting alone does not prevent spreadsheet applications from evaluating a cell.
        if field.starts_with(['\t', '\r', '\n'])
            || field
                .trim_start()
                .starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
        {
            csv.push('\'');
        }
        csv.push_str(&field.replace('"', "\"\""));
        csv.push('"');
    }
    csv.push_str("\r\n");
}

fn csv(report: &Report) -> String {
    let mut csv = String::from("\u{feff}");
    let mut columns = [
        "proses_id",
        "waktu_utc",
        "versi_id",
        "versi_nomor",
        "versi_nama",
        "peringkat",
        "hasil_id",
        "perangkat_id",
        "perangkat_kode",
        "perangkat_nama",
        "penilaian_id",
        "tanggal_pemeriksaan",
        "S",
        "V",
        "kategori",
        "aturan_label_id",
    ]
    .map(str::to_owned)
    .to_vec();
    columns.extend(
        report
            .criteria
            .iter()
            .map(|criterion| format!("nilai {}", criterion.code)),
    );
    csv_row(&mut csv, &columns);
    let process = &report.process;
    for result in &report.results {
        let mut row = vec![
            process.id.to_string(),
            process.time.clone(),
            process.version_id.to_string(),
            process.version_number.to_string(),
            process.version_name.clone(),
            result.rank.to_string(),
            result.id.to_string(),
            result.device_id.to_string(),
            result.code.clone(),
            result.name.clone(),
            result.assessment_id.to_string(),
            result.date.clone(),
            score_text(result.s),
            score_text(result.v),
            result.category.clone().unwrap_or_default(),
            process.rule.map(|r| r.to_string()).unwrap_or_default(),
        ];
        row.extend(result.values.iter().map(|value| value.number.clone()));
        csv_row(&mut csv, &row);
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_repeated_checkbox_names_and_rejects_duplicate_version() {
        let fields = [("versi", "1"), ("penilaian", "10"), ("penilaian", "20")];
        let parse = |fields: &[(&str, &str)]| {
            parse_selection(
                fields
                    .iter()
                    .map(|(name, value)| ((*name).into(), (*value).into()))
                    .collect(),
            )
        };
        let (version, selection) = parse(&fields).unwrap();
        assert_eq!((version, selection), (1, vec![10, 20]));
        assert!(parse(&[("versi", "1"), ("versi", "2")]).is_err());
        assert!(parse(&[("versi", "0")]).is_err());
    }

    #[test]
    fn quotes_csv_and_neutralizes_formula_fields() {
        let mut csv = String::new();
        csv_row(
            &mut csv,
            &["Lab É, \"A\"".into(), " =2+3".into(), "0.666667".into()],
        );
        assert_eq!(csv, "\"Lab É, \"\"A\"\"\",\"' =2+3\",\"0.666667\"\r\n");
    }
}
