use crate::icons::{brand, icon};
use leptos::prelude::*;
#[cfg(feature = "ssr")]
use leptos_meta::MetaTags;
use leptos_meta::{Stylesheet, Title, provide_meta_context};
use leptos_router::{
    StaticSegment,
    components::{A, Route, Router, Routes},
};

#[cfg(feature = "ssr")]
pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html lang="id">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
                <MetaTags/>
            </head>
            <body><App/></body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/spk-lab-tik.css"/>
        <Router>
            <main class="public">
                <Routes fallback=NotFound>
                    <Route path=StaticSegment("") view=Start/>
                </Routes>
            </main>
        </Router>
    }
}

#[component]
fn Start() -> impl IntoView {
    view! {
        <Title text="SPK Lab TIK"/>
        <section class="entry-card">
            {brand("/")}
            <div class="illustration" aria-hidden="true">
                <svg viewBox="0 0 340 154" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round">
                    <g stroke="#ffffff38" stroke-width="1">
                        <path d="M0 50H340M0 103H340M52 0V154M112 0V154M228 0V154M288 0V154"/>
                    </g>
                    <rect x="105" y="26" width="130" height="86" rx="8" fill="#262629"/>
                    <path d="M105 96H235M160 112L157 127M180 112L183 127M144 127H196"/>
                    <path d="M124 66H146L155 50L167 82L179 40L189 66H215" stroke="#c9b5ff" stroke-width="2.5"/>
                    <g fill="#fafafa"><circle cx="170" cy="104" r="1.5"/><circle cx="53" cy="50" r="3"/><circle cx="288" cy="103" r="3"/></g>
                </svg>
            </div>
            <h1>"Prioritas perbaikan perangkat TIK"</h1>
            <p>"Nilai kondisi perangkat laboratorium dan ruang kelas, lalu tentukan urutan perbaikannya."</p>
            <a class="access-button" href="/masuk" rel="external">"Masuk"{icon("arrow-right")}</a>
        </section>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    #[cfg(feature = "ssr")]
    if let Some(response) = use_context::<leptos_axum::ResponseOptions>() {
        response.set_status(axum::http::StatusCode::NOT_FOUND);
    }

    view! {
        <Title text="Halaman tidak ditemukan | SPK Lab TIK"/>
        <section class="entry-card">
            {brand("/")}
            <strong class="error-code">"404"</strong>
            <h1>"Halaman tidak ditemukan"</h1>
            <p>"Periksa kembali alamat halaman atau mulai dari halaman awal."</p>
            <A href="/" attr:class="access-button">{icon("arrow-left")}"Kembali ke halaman awal"</A>
        </section>
    }
}
