use axum::Router;

pub mod config;
pub mod health;
pub mod state;

use state::AppState;

pub fn app(state: AppState) -> Router {
    Router::new()
        .nest("/health", health::router())
        .with_state(state)
}
