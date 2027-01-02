use std::sync::Arc;

use axum::extract::State;
use axum::Json;
use chrono::Utc;
use kilat_core::domain::added_ad::AddedAd;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::source_search::PERSON_PRIORITY;
use kilat_sources::collect::{find_ad_link, AdLink};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use super::added_ads::{build_problem, save_added_picture, save_new_ad, AddedView};
use crate::add_request_schema;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::job_wait::wait_for_job;
use crate::http::marketing::source_start::{is_source_open, start_job, SearchStart};
use crate::http::valid_json::ValidJson;
use crate::http::AppState;
use zod_rs::prelude::*;

const DAILY_LINKS: i64 = 50;
const LINK_UNREAD: &str = "kilat cannot read this link. Add a screenshot of the ad.";
const TOO_MANY: &str = "You added many links today. Add a screenshot of the ad.";

#[derive(Deserialize, utoipa::ToSchema, ZodSchema)]
pub struct AdLinkRequest {
    #[zod(max_length(16384))]
    pub link: String,
}

add_request_schema!(AdLinkRequest);

async fn read_link(
    state: &AppState,
    reader: ShopReader,
    link: &AdLink,
) -> Result<Option<AdDraft>, DomainError> {
    let start = SearchStart {
        priority: PERSON_PRIORITY,
        tries: 1,
    };
    let job = start_job(state, reader.catalog_id, (&link.build_request(), start)).await?;
    let timeout = state.marketing.boards.link_timeout;
    let finished = wait_for_job(state, job.id, timeout).await?;
    let result = finished.and_then(|job| job.result);
    let result = result.filter(|result| result["blocked"] != Value::Bool(true));
    Ok(result.and_then(|result| link.read_ad(&result["extracted"])))
}

async fn load_link_picture(state: &AppState, workspace_id: Uuid, url: &str) -> Option<String> {
    let marketing = &state.marketing;
    let picture = marketing.brand_state.site_pictures.fetch_picture(url);
    let picture = tokio::time::timeout(marketing.boards.picture_timeout, picture);
    let saved = match picture.await {
        Ok(Ok(picture)) => save_added_picture(state, workspace_id, &picture.bytes).await,
        Ok(Err(error)) => Err(error),
        Err(_) => Err(DomainError::Upstream("The picture took too long.".into())),
    };
    let saved = saved.inspect_err(|error| {
        tracing::warn!(%error, "The picture of an added ad was not saved.");
    });
    saved.ok()
}

async fn save_link_ad(
    state: &AppState,
    workspace_id: Uuid,
    draft: AdDraft,
) -> Result<Json<AddedView>, DomainError> {
    let image_key = match &draft.image_url {
        Some(url) => load_link_picture(state, workspace_id, url).await,
        None => None,
    };
    let details = AdDraft {
        image_url: None,
        ..draft
    };
    let ad = AddedAd {
        image_key,
        ..AddedAd::build(workspace_id, details, Utc::now())
    };
    save_new_ad(state, ad).await
}

#[utoipa::path(post, path = "/api/v1/ads/added/links", tag = "Folders", security(("api_key" = [])),
    request_body = AdLinkRequest,
    responses((status = 200, body = AddedView, description = "kilat read this one ad. Only this workspace can see it"),
              (status = 400, description = "kilat cannot read this link")))]
pub async fn read_ad_link(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    ValidJson(body): ValidJson<AdLinkRequest>,
) -> ApiResult<Json<AddedView>> {
    let reader = member.build_reader()?;
    let link = find_ad_link(&body.link).ok_or_else(|| build_problem(LINK_UNREAD))?;
    if !is_source_open(&state, link.get_source()) {
        return Err(build_problem(LINK_UNREAD).into());
    }
    let day = Utc::now().date_naive();
    let key = format!("added_links:{}:{day}", member.workspace_id);
    let slots = &state.marketing.brand_state.searches;
    if !slots.try_take_slot(&key, DAILY_LINKS).await? {
        return Err(DomainError::QuotaExceeded(TOO_MANY.to_string()).into());
    }
    let draft = read_link(&state, reader, &link).await?;
    let draft = draft.ok_or_else(|| build_problem(LINK_UNREAD))?;
    Ok(save_link_ad(&state, member.workspace_id, draft).await?)
}
