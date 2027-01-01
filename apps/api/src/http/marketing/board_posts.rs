use kilat_core::domain::bookmark::Bookmark;
use serde::Serialize;
use uuid::Uuid;

use crate::http::error::ApiResult;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct AdPost {
    pub id: Uuid,
    pub ad_id: Uuid,
}

pub async fn list_item_posts(
    state: &AppState,
    workspace_id: Uuid,
    items: &[Bookmark],
) -> ApiResult<Vec<AdPost>> {
    let Ok(service) = state.marketing.posts.find_service() else {
        return Ok(Vec::new());
    };
    let ads = items.iter().filter(|item| item.ad.is_some());
    let ads: Vec<Uuid> = ads.map(|item| item.details.target_id).collect();
    let posts = service.posts.list_ad_posts(workspace_id, &ads).await?;
    let rows = posts.into_iter().filter_map(|post| {
        let ad_id = post.ad_id?;
        Some(AdPost { id: post.id, ad_id })
    });
    Ok(rows.collect())
}
