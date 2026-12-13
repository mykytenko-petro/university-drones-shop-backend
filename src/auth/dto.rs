use serde::{Deserialize, Serialize};
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub(super) struct RegistrationRequestBody {
	#[validate(email(message = "Invalid email format"))]
	pub email: String,

	#[validate(length(min = 8, max = 72, message = "Password must be 8–72 characters"))]
	pub password: String,

	#[validate(length(min = 8, max = 72, message = "Password must be 8–72 characters"))]
	pub confirm_password: String,

	#[validate(length(min = 1, max = 50, message = "Name is required"))]
	pub name: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct AuthResponse {
	pub email: String,
	pub password: String,
	pub first_name: String,
}
