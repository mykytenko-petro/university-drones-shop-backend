use axum::Router;

pub mod auth;
pub mod config;
pub mod error;
pub mod health;
pub mod state;

use state::AppState;

pub fn app(state: AppState) -> Router {
	Router::new()
		.nest("/health", health::router())
		.with_state(state)
}
