use axum::{Json, extract::{Path, State, Query}, http::StatusCode};

use crate::http::{dto::{BengkelNearbyResponse, BengkelRequest, BengkelResponse, NearbyQuery}, error::AppError, state::AppState};

pub async fn create(
    State(state): State<AppState>,
    Json(body): Json<BengkelRequest>,
) -> Result<(StatusCode, Json<BengkelResponse>), AppError> {
    let b = state.bengkel.create(body.nama, body.lokasi, body.latitude, body.longitude).await?;

    Ok((StatusCode::CREATED, Json(b.into())))
}

pub async fn list(
    State(state): State<AppState>,
) -> Result<Json<Vec<BengkelResponse>>, AppError> {
    let items = state.bengkel.list().await?;
    Ok(Json(items.into_iter().map(Into::into).collect()))
}

pub async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<BengkelResponse>, AppError> {
    state
        .bengkel
        .get(id)
        .await?
        .map(|b| Json(b.into()))
        .ok_or(AppError::NotFound)
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<BengkelRequest>,
) -> Result<Json<BengkelResponse>, AppError> {
    let b = state
        .bengkel
        .update(id, body.nama, body.lokasi, body.latitude, body.longitude)
        .await?;
    Ok(Json(b.into()))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, AppError> {
    if state.bengkel.delete(id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(AppError::NotFound)
    }
}

// GET /bengkel/nearby?latitude=-3.9&longitude=119.8&radius=5000&limit=10
pub async fn nearby(
    State(state): State<AppState>,
    Query(q): Query<NearbyQuery>,
) -> Result<Json<Vec<BengkelNearbyResponse>>, AppError> {
    let hasil = state
        .bengkel
        .find_nearby(q.latitude, q.longitude, q.radius, q.limit)
        .await?;

    Ok(Json(
        hasil
            .into_iter()
            .map(|(b, jarak)| BengkelNearbyResponse {
                bengkel: b.into(),
                jarak_meter: jarak,
            })
            .collect(),
    ))
}