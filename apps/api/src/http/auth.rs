use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use kilat_core::domain::entity::Tenant;
use kilat_core::domain::error::DomainError;

use super::access::{
    find_header_key, load_signed_in, load_team_tenant, load_visitor, validate_team, Visitor,
};
use super::error::ApiError;
use super::AppState;

pub struct AuthenticatedTenant(pub Tenant);

impl FromRequestParts<Arc<AppState>> for AuthenticatedTenant {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        match load_visitor(&parts.headers, state).await? {
            Visitor::Key(tenant) => Ok(Self(*tenant)),
            Visitor::Person(signed_in) => Ok(Self(load_team_tenant(&signed_in, state).await?)),
        }
    }
}

pub struct AdminAuth;

fn is_constant_time_equal(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

impl FromRequestParts<Arc<AppState>> for AdminAuth {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let Some(key) = find_header_key(&parts.headers) else {
            validate_team(&load_signed_in(&parts.headers, state).await?, state)?;
            return Ok(Self);
        };
        if is_constant_time_equal(key.as_bytes(), state.admin_key.as_bytes()) {
            return Ok(Self);
        }
        Err(DomainError::Unauthorized.into())
    }
}

#[cfg(test)]
#[path = "auth_tests.rs"]
mod tests;
