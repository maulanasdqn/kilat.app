use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::fetch_json;
use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::project_types::ProjectCard;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SalesProject {
    pub id: String,
    pub name: String,
    pub status: String,
    pub card_number: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SalesDesk {
    pub title: String,
    pub website: String,
    pub projects: Vec<SalesProject>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CompanyFacts {
    pub lines: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContactState {
    Found,
    Missing,
    Closed,
    Abroad,
    Unread,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContactPage {
    Contact,
    Home,
    About,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CompanyContact {
    pub state: ContactState,
    pub address: Option<String>,
    pub page: Option<ContactPage>,
    pub page_url: Option<String>,
    pub has_refusal: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CompanyDraft {
    pub project_id: String,
    pub title: String,
    pub website: String,
    pub email: String,
}

pub async fn load_sales(shop_id: &str) -> Result<SalesDesk, ApiError> {
    fetch_json(&format!("/shops/{shop_id}/sales")).await
}

pub async fn load_facts(shop_id: &str) -> Result<CompanyFacts, ApiError> {
    fetch_json(&format!("/shops/{shop_id}/sales/facts")).await
}

pub async fn find_contact(shop_id: &str) -> Result<CompanyContact, ApiError> {
    send_json(&format!("/shops/{shop_id}/sales/contact"), &json!({})).await
}

pub async fn add_company(shop_id: &str, draft: &CompanyDraft) -> Result<ProjectCard, ApiError> {
    send_json(&format!("/shops/{shop_id}/sales"), draft).await
}
