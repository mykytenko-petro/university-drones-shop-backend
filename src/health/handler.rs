use axum::{Json, http::StatusCode, response::IntoResponse};
use chrono::Utc;

use crate::health::dto::HealthResponse;

pub async fn health() -> impl IntoResponse {
	(
		StatusCode::OK,
		Json(HealthResponse {
			status: "ok",
			timestamp: Utc::now(),
		}),
	)
}
