use kilat_core::domain::account::Credentials;
use serde::Deserialize;

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LogInRequest {
    #[serde(flatten)]
    pub credentials: Credentials,
    #[serde(default)]
    pub code: Option<String>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct EmailRequest {
    pub email: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct LinkRequest {
    pub token: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct NewPasswordRequest {
    pub token: String,
    pub password: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
#[schema(as = OwnerPassword)]
pub struct PasswordRequest {
    pub password: String,
}
