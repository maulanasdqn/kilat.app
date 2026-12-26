use futures_util::future::try_join_all;
use kilat_core::domain::bookmark::{BookmarkKind, SavedRef};
use kilat_core::domain::brand_news::is_live;
use kilat_core::domain::brand_taste::{sort_fitting_ads, FitReason, FittingAd};
use kilat_core::domain::idea_ads::{AdOrigin, IdeaAd};
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::week_idea::LONG_AD_DAYS;

use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::marketing::boards::added_ads::find_open_ad;
use crate::http::marketing::brand_ads::{load_near_ads, load_taste};
use crate::http::marketing::post_source::has_ad_words;
use crate::http::AppState;

const MOST_SAVED: usize = 10;

async fn load_saved_ads(
    state: &AppState,
    reader: ShopReader,
    saved: Vec<SavedRef>,
) -> ApiResult<Vec<IdeaAd>> {
    let ids = saved
        .into_iter()
        .filter(|row| row.kind == BookmarkKind::Ad)
        .take(MOST_SAVED);
    let ads = ids.map(|row| find_open_ad(state, reader, row.target_id));
    let ads = try_join_all(ads).await?.into_iter().flatten();
    let origin = AdOrigin::Saved;
    Ok(ads.map(|ad| IdeaAd { ad, origin }).collect())
}

fn build_idea_ad(row: FittingAd) -> Option<IdeaAd> {
    let is_long = row.ad.days_running.is_some_and(|days| days >= LONG_AD_DAYS);
    let origin = match row.reason {
        FitReason::Follows(_) => AdOrigin::Followed,
        FitReason::Sells(_) | FitReason::About(_) => AdOrigin::Market,
    };
    let ad = row.ad;
    (is_long && is_live(&ad)).then_some(IdeaAd { ad, origin })
}

pub(super) async fn load_idea_ads(
    state: &AppState,
    member: &WorkspaceMember,
) -> ApiResult<Vec<IdeaAd>> {
    let reader = member.build_reader()?;
    let bookmarks = &state.marketing.boards.bookmarks;
    let saved = bookmarks.list_saved(member.workspace_id).await?;
    let mut ads = load_saved_ads(state, reader, saved).await?;
    let taste = load_taste(state, reader).await?;
    let found = load_near_ads(state, reader.catalog_id, &taste).await?;
    for row in sort_fitting_ads(found, &taste) {
        if !ads.iter().any(|known| known.ad.id == row.ad.id) {
            ads.extend(build_idea_ad(row));
        }
    }
    let brand = state.marketing.brands.find_brand(member.workspace_id);
    let brand = brand.await?;
    let left_out = brand.build_left_out();
    ads.retain(|row| has_ad_words(&row.ad.details) && row.is_open(left_out));
    Ok(ads)
}
