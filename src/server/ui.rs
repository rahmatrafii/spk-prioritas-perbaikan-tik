//! Shared server-rendered navigation. Handlers enforce permissions before rendering.
use super::auth::{Access, SessionUser, document};
use crate::icons::{brand, icon};
use axum::{http::StatusCode, response::Response};
use leptos::prelude::*;

pub fn workspace(
    user: &SessionUser,
    section: &str,
    title: &str,
    status: StatusCode,
    body: impl IntoView + 'static,
) -> Response {
    layout(user, section, title, status, (), body)
}

pub fn layout(
    user: &SessionUser,
    section: &str,
    title: &str,
    status: StatusCode,
    foot: impl IntoView + 'static,
    body: impl IntoView + 'static,
) -> Response {
    let body = body.into_any();
    let foot = foot.into_any();
    let links = [
        ("/dasbor", "Dasbor", "layout-dashboard", Access::ReadResults),
        (
            "/lokasi-perangkat",
            "Lokasi dan perangkat",
            "monitor",
            Access::ManageDevices,
        ),
        (
            "/kriteria",
            "Kriteria dan skala",
            "sliders-horizontal",
            Access::ReadConfiguration,
        ),
        (
            "/penilaian",
            "Penilaian",
            "clipboard-check",
            Access::WriteAssessments,
        ),
        (
            "/hasil-wp",
            "Hasil WP",
            "chart-no-axes-column",
            Access::ReadResults,
        ),
        (
            "/prediksi",
            "Prediksi prioritas",
            "brain-circuit",
            Access::Predict,
        ),
        (
            "/evaluasi",
            "Evaluasi model",
            "chart-spline",
            Access::ReadResults,
        ),
        ("/akun", "Kelola akun", "users", Access::ManageAccounts),
    ]
    .into_iter()
    .filter(|entry| user.require(entry.3).is_ok())
    .map(|(url, label, glyph, _)| {
        view! { <a href=url aria-current=(url==section).then_some("page")>{icon(glyph)}{label}</a> }
    })
    .collect_view();
    let initials = user
        .name
        .split_whitespace()
        .filter_map(|s| s.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();
    let search = user.require(Access::ManageDevices).is_ok() && section != "/lokasi-perangkat";
    let area = match section {
        "/dasbor" => "Dasbor",
        "/hasil-wp" => "Hasil WP",
        "/evaluasi" => "Evaluasi model",
        "/kriteria" => "Kriteria dan skala",
        "/lokasi-perangkat" => "Inventaris",
        "/prediksi" => "Prediksi prioritas",
        _ => "SPK Lab TIK",
    };
    document(
        title,
        status,
        view! {
            <a class="skip" href="#konten">"Lewati ke konten"</a>
            <div class="shell">
                <aside id="sidebar" popover="auto">
                    <div class="brand-row">
                        {brand("/dasbor")}
                        <button class="quiet mobile" type="button" aria-label="Tutup menu" popovertarget="sidebar" popovertargetaction="hide">{icon("x")}</button>
                    </div>
                    <nav aria-label="Menu utama">{links}</nav>
                    {foot}
                </aside>
                <div class="work">
                    <header class="topbar">
                        <button class="quiet mobile opener" type="button" popovertarget="sidebar" aria-controls="sidebar">{icon("menu")}"Menu"</button>
                        {if search {view!{
                            <form class="top-search" action="/lokasi-perangkat" method="get" role="search">
                                <button type="submit" aria-label="Cari perangkat">{icon("search")}</button>
                                <label class="sr" for="device-search">"Cari kode perangkat"</label>
                                <input id="device-search" type="search" name="kode" maxlength="32" placeholder="Cari kode perangkat"/>
                            </form>
                        }.into_any()} else {view!{<span class="section-name">{area}</span>}.into_any()}}
                        <div class="profile">
                            <span class="avatar" aria-hidden="true">{initials}</span>
                            <div><strong>{user.name.clone()}</strong><span>{user.role.name()}</span></div>
                        </div>
                        <form method="post" action="/keluar">
                            <button class="quiet logout" type="submit" aria-label="Keluar" title="Keluar">{icon("log-out")}</button>
                        </form>
                    </header>
                    <main id="konten" tabindex="-1">{body}</main>
                </div>
            </div>
        },
    )
}
