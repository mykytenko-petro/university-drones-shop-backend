use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct HealthResponse {
	pub status: &'static str,
	pub timestamp: DateTime<Utc>,
}
