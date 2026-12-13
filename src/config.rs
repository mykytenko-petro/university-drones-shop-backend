use std::env;

#[derive(Debug, Clone)]
pub struct Config {
	pub host: String,
	pub port: u16,
	pub database_url: String,
}

impl Config {
	pub fn from_env() -> Self {
		dotenvy::dotenv().ok();

		let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
		let port = env::var("PORT")
			.map(|p| p.parse::<u16>().expect("PORT must be a valid u16"))
			.unwrap_or(2232);

		let database_url = env::var("DATABASE_URL").expect("Provide database url");

		Self {
			host,
			port,
			database_url,
		}
	}
}
