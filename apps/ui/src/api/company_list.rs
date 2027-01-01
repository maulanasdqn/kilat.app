use serde::Deserialize;
use serde::Serialize;
use serde_json::json;

use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::project_types::ProjectCard;
use crate::api::sales_calls::CompanyContact;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CompanyLook {
    pub title: String,
    pub website: String,
    pub card_number: Option<i64>,
    pub contact: Option<CompanyContact>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CompanyWords {
    pub title: String,
    pub website: String,
    pub email: String,
}

pub async fn find_company(project_id: &str, website: &str) -> Result<CompanyLook, ApiError> {
    let path = format!("/projects/{project_id}/companies/look");
    send_json(&path, &json!({ "website": website })).await
}

pub async fn add_companies(
    project_id: &str,
    companies: &[CompanyWords],
) -> Result<Vec<ProjectCard>, ApiError> {
    let path = format!("/projects/{project_id}/companies");
    send_json(&path, &json!({ "companies": companies })).await
}
