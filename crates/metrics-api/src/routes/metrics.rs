use crate::query_client::query_metrics;
use axum::{
    extract::{Json, Path, Query},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;

pub async fn health_handler() -> impl IntoResponse {
    "Ok".to_string()
}

#[derive(Deserialize)]
pub struct TimeRange {
    start: i64,
    end: i64,
}

pub async fn get_metrics_handler(
    Path((name, host)): Path<(String, String)>,
    Query(range): Query<TimeRange>,
) -> impl IntoResponse {
    match query_metrics(&name, &host, range.start, range.end).await {
        Ok(metrics) => (StatusCode::OK, Json(metrics).into_response()),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            e.to_string().into_response(),
        ),
    }
}
