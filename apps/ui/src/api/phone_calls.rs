use serde::Deserialize;
use serde::Serialize;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::update_quiet;
use crate::api::client::ApiError;

const PATH: &str = "/account/phone";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PhoneView {
    pub is_open: bool,
    pub public_key: String,
    pub address: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Phone {
    pub address: String,
    pub public_key: String,
    pub secret: String,
}

pub async fn load_phone() -> Result<PhoneView, ApiError> {
    fetch_json(PATH).await
}

pub async fn save_phone(phone: &Phone) -> Result<(), ApiError> {
    update_quiet(PATH, phone).await
}

pub async fn delete_phone() -> Result<(), ApiError> {
    delete_quiet(PATH).await
}
