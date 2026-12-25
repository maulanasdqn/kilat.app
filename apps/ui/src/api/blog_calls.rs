use serde::Deserialize;
use serde_json::json;

use crate::api::client::delete_quiet;
use crate::api::client::fetch_json;
use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::post_types::Post;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct BlogSite {
    pub is_open: bool,
    pub name: Option<String>,
    #[serde(default)]
    pub brand_site: Option<String>,
    pub is_lost: bool,
    pub planned_count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct BlogPage {
    pub name: String,
    pub approve_page: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlogPassword {
    pub address: String,
    pub user: String,
    pub password: String,
}

impl BlogSite {
    pub fn can_post(&self) -> bool {
        self.is_open && self.name.is_some() && !self.is_lost
    }
}

pub async fn load_blog() -> Result<BlogSite, ApiError> {
    fetch_json("/blog").await
}

pub async fn start_blog(address: &str, post_id: Option<&str>) -> Result<BlogPage, ApiError> {
    let body = json!({ "address": address, "post_id": post_id });
    send_json("/blog/start", &body).await
}

pub async fn save_blog_login(key: &str, login: &BlogPassword) -> Result<BlogSite, ApiError> {
    let body = json!({ "key": key, "user": login.user, "password": login.password });
    send_json("/blog/finish", &body).await
}

pub async fn save_blog_password(login: &BlogPassword) -> Result<BlogSite, ApiError> {
    let body = json!({
        "address": login.address, "user": login.user, "password": login.password,
    });
    send_json("/blog/password", &body).await
}

pub async fn delete_blog() -> Result<(), ApiError> {
    delete_quiet("/blog").await
}

pub async fn start_delivery(id: &str) -> Result<Post, ApiError> {
    send_json(&format!("/posts/{id}/delivery"), &json!({})).await
}

pub async fn stop_delivery(id: &str) -> Result<Post, ApiError> {
    send_action(&format!("/posts/{id}/delivery"), ApiAction::Delete).await
}
