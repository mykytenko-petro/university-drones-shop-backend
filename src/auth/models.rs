use chrono::{DateTime, Utc};

pub struct User {
	pub id: i32,

	pub email: String,
	pub password_hash: String,
	pub first_name: String,
	pub last_name: Option<String>,
	pub patronymic: Option<String>,
	pub birth_date: DateTime<Utc>,
	pub phone: Option<String>,
}

pub(super) struct Session {
	pub id: i32,

	pub token_hash: String,
	pub created_at: DateTime<Utc>,
	pub expires_at: DateTime<Utc>,

	pub user_id: i32,
}
