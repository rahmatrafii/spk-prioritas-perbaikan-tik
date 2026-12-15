use std::error::Error;

use axum::{Extension, Router, routing::get};
use leptos::prelude::get_configuration;
use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
use spk_lab_tik::{
    app::{App, shell},
    server::{auth, db, learning, operations, wp},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    if let Err(error) = dotenvy::dotenv()
        && !error.not_found()
    {
        return Err(error.into());
    }

    let database_url = std::env::var("DATABASE_URL")
        .map_err(|_| std::io::Error::other("Isi DATABASE_URL di .env atau variabel lingkungan."))?;
    let pool = db::connect(&database_url).await?;

    if std::env::args().nth(1).as_deref() == Some("buat-akun-demo") {
        auth::buat_akun_demo(&pool).await?;
        operations::seed_demo(&pool).await?;
        return Ok(());
    }

    let options = get_configuration(None)?.leptos_options;
    let address = options.site_addr;
    let auth_config = auth::AuthConfig::from_env(address)?;
    let routes = generate_route_list(App);
    let render_options = options.clone();

    let app = Router::new()
        .route("/healthz", get(db::health))
        .merge(auth::routes())
        .merge(operations::routes())
        .merge(learning::routes())
        .merge(wp::routes())
        .leptos_routes(&options, routes, move || shell(render_options.clone()))
        .fallback(file_and_error_handler(shell))
        .layer(Extension(pool))
        .layer(Extension(auth_config))
        .with_state(options);

    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("SPK Lab TIK berjalan di http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}
