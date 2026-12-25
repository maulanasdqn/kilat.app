use std::sync::Arc;
use std::time::Duration;

use kilat_core::application::blog_service::BlogService;
use kilat_core::domain::blog::BlogLink;
use kilat_core::domain::error::DomainError;
use kilat_core::infrastructure::rate_window::RateWindow;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::http::access::WorkspaceMember;

const TRY_WINDOW: Duration = Duration::from_secs(10 * 60);
const MAX_TRIES: u32 = 20;
const BLOG_CLOSED: &str = "You cannot connect WordPress yet. Post by hand for now.";

pub struct BlogState {
    pub service: Option<Arc<BlogService>>,
    pub tries: RateWindow,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct AddressRequest {
    pub address: String,
    pub post_id: Option<Uuid>,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct FinishRequest {
    pub key: String,
    pub user: String,
    pub password: String,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct PasswordRequest {
    pub address: String,
    pub user: String,
    pub password: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BlogPage {
    pub name: String,
    pub approve_page: Option<String>,
}

#[derive(Default, Serialize, utoipa::ToSchema)]
pub struct BlogView {
    pub is_open: bool,
    pub name: Option<String>,
    pub address: Option<String>,
    pub brand_site: Option<String>,
    pub is_lost: bool,
    pub planned_count: usize,
}

impl BlogState {
    pub fn new(service: Option<Arc<BlogService>>) -> Self {
        Self {
            service,
            tries: RateWindow::new(TRY_WINDOW),
        }
    }

    pub fn find_service(&self) -> Result<&Arc<BlogService>, DomainError> {
        let service = self.service.as_ref();
        service.ok_or_else(|| DomainError::NotConfigured(BLOG_CLOSED.to_string()))
    }

    pub async fn find_link(&self, workspace_id: Uuid) -> Result<Option<BlogLink>, DomainError> {
        match &self.service {
            Some(service) => service.parts.links.find_link(workspace_id).await,
            None => Ok(None),
        }
    }

    pub fn try_take(&self, member: &WorkspaceMember) -> Result<&Arc<BlogService>, DomainError> {
        let service = self.find_service()?;
        let key = member.workspace_id.to_string();
        if self.tries.try_take(&key, MAX_TRIES) {
            return Ok(service);
        }
        Err(DomainError::TooManyTries)
    }
}
