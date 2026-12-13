use axum::Router;

pub mod config;
pub mod state;
pub mod health;

use state::AppState;

pub fn app(state: AppState) -> Router {
	Router::new()
		.nest("/health", health::router())
		.with_state(state)
}
