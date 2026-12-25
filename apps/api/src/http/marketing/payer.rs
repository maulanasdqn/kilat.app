use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::http::access::{load_signed_in, WorkspaceMember};
use crate::http::error::ApiError;
use crate::http::AppState;

pub struct Payer {
    pub workspace_id: Uuid,
    pub email: String,
}

impl FromRequestParts<Arc<AppState>> for Payer {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let signed_in = load_signed_in(&parts.headers, state).await?;
        let member = WorkspaceMember::from_request_parts(parts, state).await?;
        member.validate_owner()?;
        Ok(Self {
            workspace_id: member.workspace_id,
            email: signed_in.person.email,
        })
    }
}
