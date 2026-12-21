use anyhow::Ok;
use axum::{Router, routing::get};

use crate::infrastructure::database;

mod infrastructure;
mod domain;
mod application;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")?;
    
    let pool = database::connect(&database_url).await?;
    database::run_migrations(&pool).await?;
    println!("migrasi database berhasil");

    let app = Router::new().route("/health", get(|| async {"OK"}));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server berjalan pada http://0.0.0.0:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
