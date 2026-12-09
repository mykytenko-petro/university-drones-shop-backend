use axum::{Router, routing::get};

use crate::state::AppState;

use super::handler::say_ok;

pub fn router() -> Router<AppState> {
    Router::new().route("/", get(say_ok))
}
