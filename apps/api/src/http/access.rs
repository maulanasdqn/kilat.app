use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::HeaderMap;
use kilat_core::domain::account::{MemberRole, Person, SignedIn};
use kilat_core::domain::entity::Tenant;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::mail_choice::MailKind;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::yes_guest::YesLink;
use uuid::Uuid;

use super::accounts::build_no_catalog;
use super::error::ApiError;
use super::marketing::plan_end::validate_open_ads;
use super::session_cookie::find_session_token;
use super::AppState;

const API_KEY_HEADER: &str = "x-api-key";
const TEAM_ONLY: &str = "Only the kilat team can open this.";
const OWNER_ONLY: &str =
    "Only the owner of this workspace sees the payment. Ask the owner for this.";
const CONFIRM_FIRST: &str = "Confirm your email first. Open the link that we sent to you.";

pub enum Visitor {
    Key(Box<Tenant>),
    Person(Box<SignedIn>),
}

pub fn find_header_key(headers: &HeaderMap) -> Option<&str> {
    headers.get(API_KEY_HEADER)?.to_str().ok()
}

fn validate_active(tenant: &Tenant) -> Result<(), DomainError> {
    if tenant.active {
        return Ok(());
    }
    Err(DomainError::TenantInactive)
}

pub async fn load_signed_in(
    headers: &HeaderMap,
    state: &AppState,
) -> Result<SignedIn, DomainError> {
    let token = find_session_token(headers).ok_or(DomainError::Unauthorized)?;
    let found = state.accounts.service.find_session(&token).await?;
    let signed_in = found.ok_or(DomainError::Unauthorized)?;
    validate_active(&signed_in.tenant)?;
    Ok(signed_in)
}

pub async fn load_visitor(headers: &HeaderMap, state: &AppState) -> Result<Visitor, DomainError> {
    let Some(key) = find_header_key(headers) else {
        let signed_in = load_signed_in(headers, state).await?;
        return Ok(Visitor::Person(Box::new(signed_in)));
    };
    let found = state.tenant_repo.find_by_api_key(key).await?;
    let tenant = found.ok_or(DomainError::Unauthorized)?;
    validate_active(&tenant)?;
    Ok(Visitor::Key(Box::new(tenant)))
}

pub fn validate_team(signed_in: &SignedIn, state: &AppState) -> Result<(), DomainError> {
    if state.accounts.is_team(&signed_in.person) {
        return Ok(());
    }
    Err(DomainError::Forbidden(TEAM_ONLY.to_string()))
}

pub async fn load_team_tenant(
    signed_in: &SignedIn,
    state: &AppState,
) -> Result<Tenant, DomainError> {
    validate_team(signed_in, state)?;
    let id = state.accounts.find_catalog_id()?;
    let found = state.tenant_repo.find_by_id(id).await?;
    found.ok_or_else(|| DomainError::NotFound(format!("tenant {id}")))
}

pub struct WorkspaceMember {
    pub workspace_id: Uuid,
    catalog_id: Option<Uuid>,
    pub is_confirmed: bool,
    pub person_id: Option<Uuid>,
    pub can_remind: bool,
    pub has_plan: bool,
    pub role: MemberRole,
    pub guest_email: Option<String>,
}

impl WorkspaceMember {
    fn build_person(signed_in: &SignedIn, state: &AppState) -> Self {
        let catalog_id = state.accounts.catalog_id;
        let team_workspace = catalog_id.filter(|_| state.accounts.is_team(&signed_in.person));
        Self {
            workspace_id: team_workspace.unwrap_or(signed_in.tenant.id),
            catalog_id,
            is_confirmed: signed_in.person.is_confirmed(),
            person_id: Some(signed_in.person.id),
            can_remind: signed_in.person.can_get_mail(MailKind::Due),
            has_plan: team_workspace.is_none(),
            role: signed_in.role,
            guest_email: None,
        }
    }

    pub fn build_absent(person: &Person, workspace_id: Uuid, state: &AppState) -> Self {
        let catalog_id = state.accounts.catalog_id;
        Self {
            workspace_id,
            catalog_id,
            is_confirmed: person.is_confirmed(),
            person_id: Some(person.id),
            can_remind: person.can_get_mail(MailKind::Due),
            has_plan: catalog_id != Some(workspace_id),
            role: MemberRole::Editor,
            guest_email: None,
        }
    }

    pub fn build_link(link: &YesLink, state: &AppState) -> Self {
        let catalog_id = state.accounts.catalog_id;
        let is_guest = link.guest_id.is_some();
        Self {
            workspace_id: link.workspace_id,
            catalog_id,
            is_confirmed: true,
            person_id: None,
            can_remind: false,
            has_plan: catalog_id != Some(link.workspace_id),
            role: MemberRole::Owner,
            guest_email: is_guest.then(|| link.email.clone()),
        }
    }

    pub fn build_reader(&self) -> Result<ShopReader, DomainError> {
        Ok(ShopReader {
            catalog_id: self.catalog_id.ok_or_else(build_no_catalog)?,
            workspace_id: self.workspace_id,
        })
    }

    pub fn validate_owner(&self) -> Result<(), DomainError> {
        match self.role {
            MemberRole::Owner => Ok(()),
            MemberRole::Editor => Err(DomainError::Forbidden(OWNER_ONLY.to_string())),
        }
    }

    pub fn validate_confirmed(&self) -> Result<(), DomainError> {
        if self.is_confirmed {
            return Ok(());
        }
        Err(DomainError::Forbidden(CONFIRM_FIRST.to_string()))
    }
}

impl FromRequestParts<Arc<AppState>> for WorkspaceMember {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        Ok(match load_visitor(&parts.headers, state).await? {
            Visitor::Key(tenant) => Self {
                workspace_id: tenant.id,
                catalog_id: Some(tenant.id),
                is_confirmed: true,
                person_id: None,
                can_remind: false,
                has_plan: false,
                role: MemberRole::Owner,
                guest_email: None,
            },
            Visitor::Person(signed_in) => Self::build_person(&signed_in, state),
        })
    }
}

pub struct CatalogReader(pub ShopReader);

impl CatalogReader {
    pub fn catalog_id(&self) -> Uuid {
        self.0.catalog_id
    }
}

impl FromRequestParts<Arc<AppState>> for CatalogReader {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let member = WorkspaceMember::from_request_parts(parts, state).await?;
        validate_open_ads(state, &member).await?;
        Ok(Self(member.build_reader()?))
    }
}

#[cfg(test)]
#[path = "access_tests.rs"]
mod tests;
