use super::{
    auth::{Access, AuthError, SessionUser, page_error},
    ui,
};
use crate::icons::icon;
use axum::{Extension, http::StatusCode, response::Response};
use leptos::prelude::*;
use sqlx::PgPool;

type Process = (i64, i32, String, i64);
type Priority = (i32, String, String, Option<String>);
type Day = (String, i64, i64, bool);

struct Overview {
    counts: Option<(i64, i64, Option<i32>, bool)>,
    history: Vec<Process>,
    priorities: Vec<Priority>,
    days: Vec<Day>,
    model: Option<String>,
}

async fn overview(pool: &PgPool, user: &SessionUser) -> Result<Overview, AuthError> {
    user.require(Access::ReadResults)?;
    let mut tx = pool.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ READ ONLY")
        .execute(&mut *tx)
        .await?;
    let counts = if user.require(Access::ManageDevices).is_ok()
        && user.require(Access::WriteAssessments).is_ok()
    {
        Some(
            sqlx::query_as(
                "SELECT (SELECT count(*) FROM perangkat WHERE status='aktif'),
                    count(p.id), max(v.nomor), count(DISTINCT p.perangkat_id) >= 2
             FROM versi_kriteria v LEFT JOIN penilaian p ON p.versi_id=v.id AND p.status='final'
             WHERE v.status='aktif'",
            )
            .fetch_one(&mut *tx)
            .await?,
        )
    } else {
        None
    };
    let history=sqlx::query_as::<_,Process>(
        "SELECT p.id,p.versi_nomor,to_char(p.dihitung_pada AT TIME ZONE 'Asia/Jakarta','DD/MM/YYYY · HH24:MI'),
         (SELECT count(*) FROM hasil_wp h WHERE h.proses_id=p.id)
         FROM proses_wp p ORDER BY dihitung_pada DESC,id DESC LIMIT 5"
    ).fetch_all(&mut *tx).await?;
    let priorities =
        if let Some(latest) = history.first() {
            sqlx::query_as(
            "SELECT h.peringkat,h.perangkat_kode,h.perangkat_nama,coalesce(l.kategori,h.kategori)
             FROM hasil_wp h JOIN proses_wp p ON p.id=h.proses_id
             LEFT JOIN label_hasil_wp l ON l.hasil_id=h.id AND l.aturan_id=p.aturan_id
             WHERE p.id=$1 AND h.peringkat<=3 ORDER BY h.peringkat,h.perangkat_id"
        ).bind(latest.0).fetch_all(&mut *tx).await?
        } else {
            vec![]
        };
    let days=sqlx::query_as(
        "WITH dates AS (SELECT (now() AT TIME ZONE 'Asia/Jakarta')::date AS today),
         activity AS (SELECT (dihitung_pada AT TIME ZONE 'Asia/Jakarta')::date AS day,count(*) AS n
             FROM proses_wp,dates WHERE dihitung_pada >= (today-13)::timestamp AT TIME ZONE 'Asia/Jakarta'
             GROUP BY 1)
         SELECT to_char(today-i,'DD/MM'), coalesce(a.n,0), coalesce(b.n,0),
                EXISTS (SELECT FROM proses_wp WHERE dihitung_pada < (today-6)::timestamp AT TIME ZONE 'Asia/Jakarta')
         FROM dates CROSS JOIN generate_series(6,0,-1) i
         LEFT JOIN activity a ON a.day=today-i LEFT JOIN activity b ON b.day=today-i-7
         ORDER BY i DESC"
    ).fetch_all(&mut *tx).await?;
    let model = sqlx::query_scalar(
        "SELECT e.model FROM model_klasifikasi m JOIN eksperimen_ml e ON e.id=m.eksperimen_id
         JOIN pelatihan t ON t.id=e.pelatihan_id JOIN dataset_ml d ON d.id=t.dataset_id
         JOIN aturan_label a ON a.id=d.aturan_id JOIN versi_kriteria v ON v.id=a.versi_id
         WHERE m.aktif AND v.status='aktif' AND a.id=(SELECT max(id) FROM aturan_label WHERE versi_id=v.id)"
    ).fetch_optional(&mut *tx).await?;
    tx.commit().await?;
    Ok(Overview {
        counts,
        history,
        priorities,
        days,
        model,
    })
}

pub async fn index(
    user: Result<SessionUser, AuthError>,
    Extension(pool): Extension<PgPool>,
) -> Response {
    let user = match user {
        Ok(u) => u,
        Err(e) => return page_error(e),
    };
    let data = match overview(&pool, &user).await {
        Ok(data) => data,
        Err(AuthError::Internal) => {
            return ui::workspace(
                &user,
                "/dasbor",
                "Dasbor",
                StatusCode::INTERNAL_SERVER_ERROR,
                view! {
                    <h1>"Dasbor"</h1><p role="alert" class="access-error">"Ringkasan gagal dimuat."</p>
                    <a class="access-button" href="/dasbor">{icon("rotate-ccw")}"Coba lagi"</a>
                },
            );
        }
        Err(e) => return page_error(e),
    };
    let panel = view! {
        <section class="model-promo">
            <span class="chip-icon">{icon("brain-circuit")}</span>
            <h2>"Model prediksi"</h2>
            <p>{data.model.map(|m|format!("{m} aktif")).unwrap_or_else(||"Belum ada model yang cocok".into())}</p>
            <a href="/evaluasi">"Lihat evaluasi"{icon("arrow-up-right")}</a>
        </section>
    };
    let latest = data.history.first();
    let none = "—".to_owned();
    let mut metrics = if let Some((devices, finals, version, _)) = data.counts {
        vec![
            (
                "Perangkat aktif",
                devices.to_string(),
                "Semua lokasi".to_owned(),
                "monitor",
            ),
            (
                "Penilaian final",
                version.map_or(none.clone(), |_| finals.to_string()),
                version.map_or("Belum ada versi aktif".to_owned(), |v| format!("Versi {v}")),
                "clipboard-check",
            ),
        ]
    } else {
        vec![
            (
                "Perangkat dinilai",
                latest.map_or(none.clone(), |p| p.3.to_string()),
                "Pada WP terbaru".to_owned(),
                "monitor",
            ),
            (
                "Versi kriteria",
                latest.map_or(none.clone(), |p| p.1.to_string()),
                "Pada WP terbaru".to_owned(),
                "sliders-horizontal",
            ),
        ]
    };
    metrics.push((
        "WP terbaru",
        latest.map_or(none, |p| format!("#{}", p.0)),
        latest.map_or("Belum ada proses".to_owned(), |p| format!("{} WIB", p.2)),
        "chart-no-axes-column",
    ));
    let cards = metrics
        .into_iter()
        .map(|(title, value, hint, glyph)| {
            view! {
                <article class="metric"><h2>{title}</h2><span class="chip-icon">{icon(glyph)}</span>
                    <strong>{value}</strong><small>{hint}</small></article>
            }
        })
        .collect_view();
    let top = if let Some(p) = latest {
        let url = format!("/hasil-wp/{}", p.0);
        view! {
            <a class="subtle" href=url>"Lihat hasil"{icon("arrow-up-right")}</a>
        }
        .into_any()
    } else {
        ().into_any()
    };
    let can_run = user.require(Access::RunWeightedProduct).is_ok();
    let ready = data.counts.is_some_and(|(_, _, _, ready)| ready);
    let count = data.priorities.len();
    let tied = data
        .priorities
        .windows(2)
        .any(|pair| pair[0].0 == pair[1].0);
    let list = if data.priorities.is_empty() {
        view!{<div class="empty">{icon("list-ordered")}<strong>"Belum ada peringkat"</strong>
            <span>{if can_run {"Peringkat akan muncul setelah WP dihitung."}else{"Tunggu hasil perhitungan dari Admin atau Penilai."}}</span>
            {(can_run && ready).then(||view!{<a class="subtle" href="/hasil-wp/hitung">{icon("calculator")}"Hitung WP"</a>})}
        </div>}.into_any()
    } else {
        let items=data.priorities.into_iter().map(|(rank,code,name,category)|view!{
            <li><span class="rank" class:first=rank==1>{rank}</span><div><strong>{code}</strong><small>{name}</small></div>
                <span class="category" class:classified=category.is_some()>{category.as_deref().unwrap_or("Belum berlabel").to_owned()}</span></li>
        }).collect_view();
        view! {
            {tied.then(|| view! { <small>{format!("{count} perangkat · Ada peringkat seri")}</small> })}
            <ol class="priorities" tabindex=(count>3).then_some("0") aria-label="Urutan prioritas">{items}</ol>
        }.into_any()
    };
    let history = history_table(&data.history);
    ui::layout(
        &user,
        "/dasbor",
        "Dasbor",
        StatusCode::OK,
        panel,
        view! {
            <div class="welcome"><h1>"Selamat datang, "{user.name.clone()}</h1>
                <p>"Ringkasan perangkat dan prioritas perbaikan terbaru"</p>
            </div>
            <div class="dash">
                <div class="metrics">{cards}</div>
                <section class="panel activity">{activity(&data.days)}</section>
                <section class="panel priority">
                    <div class="panel-head"><h2>"Prioritas perbaikan"</h2>{top}</div>
                    {latest.map(|p|view!{<small>{format!("Proses #{} · Versi {}",p.0,p.1)}</small>})}
                    {list}
                </section>
                <section class="panel recent">
                    <div class="panel-head"><h2 id="riwayat">"Riwayat WP"</h2>
                        <a href="/hasil-wp" class="subtle">"Lihat semua"{icon("arrow-right")}</a>
                    </div>{history}
                </section>
            </div>
        },
    )
}

fn history_table(rows: &[Process]) -> impl IntoView + use<> {
    let empty = rows.is_empty();
    let entries=rows.iter().map(|(id,version,date,count)|view!{
        <tr><th scope="row">{format!("#{id}")}</th><td>{date.clone()}</td><td>{version.to_string()}</td>
            <td>{count.to_string()}</td><td><a class="row-link" href=format!("/hasil-wp/{id}") aria-label=format!("Buka proses #{id}")>"Buka"{icon("chevron-right")}</a></td>
        </tr>
    }).collect_view();
    if empty {
        return view! {<p class="empty">"Belum ada perhitungan WP."</p>}.into_any();
    }
    view!{
        <div class="wp-table" tabindex="0" role="region" aria-labelledby="riwayat">
            <table><thead><tr><th scope="col">"Proses"</th><th scope="col">"Waktu (WIB)"</th>
                <th scope="col">"Versi"</th><th scope="col">"Perangkat"</th><th scope="col">"Laporan"</th></tr></thead>
                <tbody>{entries}</tbody>
            </table>
        </div>
    }.into_any()
}

fn activity(days: &[Day]) -> impl IntoView + use<> {
    let total: i64 = days.iter().map(|d| d.1).sum();
    let prior = days.iter().any(|d| d.3);
    let max = days.iter().map(|d| d.1.max(d.2)).max().unwrap_or(0);
    let step = (max + 3) / 4;
    let points = |old: bool| {
        days.iter()
            .enumerate()
            .map(|(i, d)| {
                let n = if old { d.2 } else { d.1 };
                let y = 140. - 130. * n as f64 / (step.max(1) * 4) as f64;
                format!("{},{y:.2}", i * 60)
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let current = points(false);
    let previous = points(true);
    let mut active_days = days.iter().filter(|d| d.1 > 0);
    let body = if let (false, Some((day, ..)), None) =
        (prior, active_days.next(), active_days.next())
    {
        view! {
            <div class="empty">{icon("calendar-days")}
                <strong>{format!("{total} proses pada {day} WIB")}</strong>
                <span>"Grafik akan muncul setelah ada aktivitas pada hari lain."</span>
            </div>
        }
        .into_any()
    } else if max > 0 {
        let labels = days
            .iter()
            .map(|d| view! {<span>{d.0.clone()}</span>})
            .collect_view();
        let rows=days.iter().map(|d|view!{
            <tr><th scope="row">{d.0.clone()}</th><td>{d.1.to_string()}</td>{prior.then(||view!{<td>{d.2.to_string()}</td>})}</tr>
        }).collect_view();
        view!{
            <div class="chart" aria-hidden="true">
                <div class="axis">{(0..=4).rev().map(|i|view!{<span>{(step*i).to_string()}</span>}).collect_view()}</div>
                <svg viewBox="0 0 360 150" preserveAspectRatio="none">
                    <defs><linearGradient id="shade" x1="0" y1="0" x2="0" y2="1">
                        <stop offset="0%" stop-color="#6741c7" stop-opacity=".15"/>
                        <stop offset="100%" stop-color="#6741c7" stop-opacity="0"/>
                    </linearGradient></defs>
                    <path d="M0 10H360M0 42.5H360M0 75H360M0 107.5H360M0 140H360" stroke="#ececf0" fill="none"/>
                    <polygon points=format!("0,140 {current} 360,140") fill="url(#shade)"/>
                    {prior.then(||view!{<polyline points=previous stroke="#225abd" stroke-dasharray="5 4"/>})}
                    <polyline points=current stroke="#6741c7"/>
                </svg>
                <div class="dates">{labels}</div>
            </div>
            <details class="daily"><summary>"Lihat data harian"</summary>
                <table><thead><tr><th scope="col">"Tanggal"</th><th scope="col">"Proses WP"</th>{prior.then(||view!{<th scope="col">"7 hari sebelumnya"</th>})}</tr></thead>
                <tbody>{rows}</tbody></table>
            </details>
        }.into_any()
    } else {
        view!{<div class="empty">{icon("chart-spline")}<strong>"Belum ada aktivitas WP"</strong><span>"Grafik menampilkan jumlah perhitungan per hari."</span></div>}.into_any()
    };
    view! {
        <div class="panel-head"><h2>"Aktivitas WP"</h2><span class="period">{icon("calendar-days")}"7 hari terakhir"</span></div>
        <div class="legend"><span>{format!("{total} proses")}</span>{prior.then(||view!{<span>"7 hari sebelumnya"</span>})}</div>
        {body}
    }
}
