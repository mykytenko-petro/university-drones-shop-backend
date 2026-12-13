use std::{io, time::Duration};

use sqlx::postgres::PgPoolOptions;
use university_drones_shop_backend::{app, config::Config, state::AppState};

#[tokio::main]
async fn main() -> io::Result<()> {
	let config = Config::from_env();
	let db = PgPoolOptions::new()
		.max_connections(1)
		.acquire_timeout(Duration::from_secs(5))
		.connect(&config.database_url)
		.await
		.unwrap();

	sqlx::migrate!("./migrations").run(&db).await.unwrap();

	let state = AppState::new(
		config.clone(),
		db
	);

	let listener = tokio::net::TcpListener::bind((config.host.as_str(), config.port)).await?;
	let local_addr = listener.local_addr()?;
	println!("running derver on: http://{}", local_addr);

	axum::serve(listener, app(state)).await
}
