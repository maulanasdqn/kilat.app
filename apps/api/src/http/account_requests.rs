use kilat_core::domain::account::Credentials;
use serde::Deserialize;
use serde::Serialize;
use zod_rs::prelude::*;

use crate::add_request_schema;

#[derive(Serialize, Deserialize, ZodSchema, utoipa::ToSchema)]
pub struct LogInRequest {
    #[zod(min_length(1), max_length(254))]
    pub email: String,
    #[zod(min_length(1), max_length(200))]
    pub password: String,
    #[serde(default)]
    #[zod(min_length(1), max_length(20))]
    pub code: Option<String>,
}

impl LogInRequest {
    pub fn to_credentials(&self) -> Credentials {
        Credentials {
            email: self.email.clone(),
            password: self.password.clone(),
        }
    }
}

#[derive(Serialize, Deserialize, ZodSchema, utoipa::ToSchema)]
pub struct EmailRequest {
    #[zod(min_length(1), max_length(254))]
    pub email: String,
}

#[derive(Serialize, Deserialize, ZodSchema, utoipa::ToSchema)]
pub struct LinkRequest {
    #[zod(min_length(1), max_length(200))]
    pub token: String,
}

#[derive(Serialize, Deserialize, ZodSchema, utoipa::ToSchema)]
pub struct NewPasswordRequest {
    #[zod(min_length(1), max_length(200))]
    pub token: String,
    #[zod(min_length(10), max_length(200))]
    pub password: String,
}

#[derive(Serialize, Deserialize, ZodSchema, utoipa::ToSchema)]
#[schema(as = OwnerPassword)]
pub struct PasswordRequest {
    #[zod(min_length(1), max_length(200))]
    pub password: String,
}

add_request_schema!(
    LogInRequest,
    EmailRequest,
    LinkRequest,
    NewPasswordRequest,
    PasswordRequest
);

#[cfg(test)]
#[path = "account_requests_tests.rs"]
mod tests;
