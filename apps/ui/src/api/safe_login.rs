use serde::Deserialize;
use serde::Serialize;

use crate::api::account_types::Person;
use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::send_quiet;
use crate::api::client::update_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;

const STEP: &str = "/account/step";
const DEVICES: &str = "/account/devices";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct LogIn {
    pub email: String,
    pub password: String,
    pub code: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SecondStep {
    pub is_open: bool,
    pub started_at: Option<String>,
    pub spare_codes: i64,
    pub has_key: bool,
    pub is_lost: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CodePicture {
    pub size: usize,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct StepKey {
    pub key: String,
    pub address: String,
    pub picture: CodePicture,
    pub has_old_key: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OwnerProof {
    Password(String),
    Code(String),
}

#[derive(Deserialize)]
struct SpareCodes {
    codes: Vec<String>,
}

#[derive(Serialize)]
struct FirstCode {
    code: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Device {
    pub id: String,
    pub name: Option<String>,
    pub is_this: bool,
    pub seen_at: String,
}

pub async fn open_account(log_in: &LogIn) -> Result<Option<Person>, ApiError> {
    match send_json("/account/session", log_in).await {
        Ok(person) => Ok(Some(person)),
        Err(error) if error.is_code_missing() => Ok(None),
        Err(error) => Err(error),
    }
}

pub async fn load_second_step() -> Result<SecondStep, ApiError> {
    fetch_json(STEP).await
}

pub async fn create_step_key(proof: OwnerProof) -> Result<StepKey, ApiError> {
    send_json("/account/step/key", &proof).await
}

pub async fn start_second_step(code: String) -> Result<Vec<String>, ApiError> {
    let answer = update_json::<_, SpareCodes>(STEP, &FirstCode { code }).await?;
    Ok(answer.codes)
}

pub async fn create_spare_codes(proof: OwnerProof) -> Result<Vec<String>, ApiError> {
    let answer = send_json::<_, SpareCodes>("/account/step/codes", &proof).await?;
    Ok(answer.codes)
}

pub async fn stop_second_step(proof: OwnerProof) -> Result<(), ApiError> {
    send_quiet("/account/step/off", &proof).await
}

pub async fn hide_lost_step() -> Result<(), ApiError> {
    delete_quiet("/account/step/lost").await
}

pub async fn list_devices() -> Result<Vec<Device>, ApiError> {
    fetch_json(DEVICES).await
}

pub async fn delete_device(id: Option<String>) -> Result<Vec<Device>, ApiError> {
    let path = id.map_or_else(|| DEVICES.to_string(), |id| format!("{DEVICES}/{id}"));
    send_action(&path, ApiAction::Delete).await
}

#[cfg(test)]
#[path = "safe_login_tests.rs"]
mod tests;
