use sqlx::PgPool;

use crate::config::Config;

#[derive(Debug, Clone)]
pub struct AppState {
	pub config: Config,
	pub db: PgPool,
}

impl AppState {
	pub fn new(config: Config, db: PgPool) -> Self {
		Self {
			config,
			db
		}
	}
}
