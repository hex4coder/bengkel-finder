use std::sync::Arc;

use anyhow::Ok;
use axum::{Router, routing::get};

use crate::{application::bengkel_service::BengkelService, http::{routes, state::AppState}, infrastructure::{database, postgre_bengkel_repository::PostgreBengkelRepository}};

mod infrastructure;
mod domain;
mod application;
mod http;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")?;
    
    let pool = database::connect(&database_url).await?;
    database::run_migrations(&pool).await?;
    println!("migrasi database berhasil");


    let repo = PostgreBengkelRepository::new(pool);
    
    let bengkel_service = BengkelService::new(Box::new(repo));

    let state = AppState {
        bengkel: Arc::new(bengkel_service)
    };

    let app = routes::router(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("Server berjalan pada http://0.0.0.0:3000");
    
    axum::serve(listener, app).await?;
    Ok(())
}
