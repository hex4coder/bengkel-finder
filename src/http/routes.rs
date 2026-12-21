use axum::{Router, routing::{get, post, put, delete}};

use crate::http::{handlers, state::AppState};

pub fn router(state: AppState) -> Router {
    Router::new()
    .route("/bengkel", get(handlers::list).post(handlers::create))
    .route("/bengkel/nearby", get(handlers::nearby))
    .route("/bengkel/:id", 
        get(handlers::get_one)
        .put(handlers::update)
        .delete(handlers::delete)
        )
    .with_state(state)
}