use chrono::Utc;
use kilat_core::domain::account::SignedIn;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::plan_offer::{PlanOffer, TRIAL_BRANDS};
use serde::Serialize;
use uuid::Uuid;

use super::AppState;

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct OpenBrand {
    pub brand_name: Option<String>,
    pub brand_color: Option<String>,
    pub brand_count: usize,
    pub extra_brand_id: Option<Uuid>,
    pub is_waiting: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BrandOffer {
    pub currency: String,
    #[serde(flatten)]
    pub offer: PlanOffer,
}

pub struct BrandRoom {
    pub max: i64,
    pub credits_left: Option<i64>,
    pub offer: Option<BrandOffer>,
}

pub async fn load_open_brand(
    state: &AppState,
    signed_in: &SignedIn,
) -> Result<OpenBrand, DomainError> {
    let (id, person_id) = (signed_in.tenant.id, signed_in.person.id);
    let (ids, brand, wait) = tokio::try_join!(
        state.accounts.brands.list_own_brands(person_id),
        state.marketing.brands.find_brand(id),
        state.accounts.waits.find_brand_wait(id),
    )?;
    Ok(OpenBrand {
        brand_color: brand.details.colors.into_iter().next(),
        brand_name: Some(brand.details.name).filter(|name| !name.is_empty()),
        brand_count: ids.len(),
        is_waiting: wait.is_some_and(|from| from <= Utc::now()),
        extra_brand_id: Some(id).filter(|id| ids.first() != Some(id)),
    })
}

pub async fn find_first_brand(state: &AppState, workspace_id: Uuid) -> Result<Uuid, DomainError> {
    let brands = &state.accounts.brands;
    let own = brands.list_account_brands(workspace_id).await?;
    Ok(own.into_iter().next().unwrap_or(workspace_id))
}

pub async fn load_room(
    state: &AppState,
    signed_in: &SignedIn,
    count: i64,
) -> Result<BrandRoom, DomainError> {
    let credits = state.marketing.credits.as_ref();
    let credits = credits.filter(|_| !state.accounts.is_team(&signed_in.person));
    let Some(credits) = credits else {
        return Ok(BrandRoom {
            max: TRIAL_BRANDS,
            credits_left: None,
            offer: None,
        });
    };
    let now = Utc::now();
    let book = credits.load_book(signed_in.tenant.id).await?;
    let credits_left = Some(book.count_left(now));
    let Some(billing) = &credits.billing else {
        return Ok(BrandRoom {
            max: TRIAL_BRANDS,
            credits_left,
            offer: None,
        });
    };
    let prices = &billing.prices;
    let open = billing.load_open(signed_in.tenant.id).await?;
    let max = open.map_or(TRIAL_BRANDS, |open| prices.count_brands(open.plan));
    let offer = prices.find_more_brands(count.max(max));
    Ok(BrandRoom {
        max,
        credits_left,
        offer: offer.map(|offer| BrandOffer {
            currency: prices.currency.clone(),
            offer: offer.clone(),
        }),
    })
}
