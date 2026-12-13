use axum::{Router, routing::get};

use crate::state::AppState;

use super::handler::health;

pub fn router() -> Router<AppState> {
	Router::new().route("/", get(health))
}
