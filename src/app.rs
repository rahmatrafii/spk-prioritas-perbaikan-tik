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
            <main>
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
        <h1>"Prioritas Perbaikan Perangkat TIK"</h1>
        <p>"Aplikasi untuk menentukan urutan perbaikan perangkat di laboratorium dan ruang kelas."</p>
        <p>"Lingkungan pengembangan aktif. Modul operasional akan tersedia setelah fitur masuk dan pembatasan peran siap."</p>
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
        <h1>"Halaman tidak ditemukan"</h1>
        <A href="/">"Kembali ke halaman awal"</A>
    }
}
