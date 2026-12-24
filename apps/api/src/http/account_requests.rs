use serde::Deserialize;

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
