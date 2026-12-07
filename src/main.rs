use std::error::Error;

use axum::{Extension, Router, routing::get};
use leptos::prelude::get_configuration;
use leptos_axum::{LeptosRoutes, file_and_error_handler, generate_route_list};
use spk_lab_tik::{
    app::{App, shell},
    server::db,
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

    let options = get_configuration(None)?.leptos_options;
    let address = options.site_addr;
    let routes = generate_route_list(App);
    let render_options = options.clone();

    let app = Router::new()
        .route("/healthz", get(db::health))
        .leptos_routes(&options, routes, move || shell(render_options.clone()))
        .fallback(file_and_error_handler(shell))
        .layer(Extension(pool))
        .with_state(options);

    let listener = tokio::net::TcpListener::bind(address).await?;
    println!("SPK Lab TIK berjalan di http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}
