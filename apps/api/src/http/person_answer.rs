use kilat_core::domain::account::SignedIn;
use serde::Serialize;

use super::brand_room::{load_open_brand, OpenBrand};
use super::marketing::credits::{self, OpenFeatures};
use super::AppState;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct PersonResponse {
    pub email: String,
    pub is_confirmed: bool,
    pub is_team: bool,
    pub has_new_brand: bool,
    pub left_until: Option<String>,
    #[serde(flatten)]
    pub features: OpenFeatures,
    #[serde(flatten)]
    pub brand: OpenBrand,
}

pub async fn build_person(state: &AppState, signed_in: &SignedIn) -> PersonResponse {
    let person = &signed_in.person;
    let brand = load_open_brand(state, signed_in).await;
    PersonResponse {
        email: person.email.clone(),
        has_new_brand: false,
        left_until: None,
        is_confirmed: person.is_confirmed(),
        is_team: state.accounts.is_team(person),
        features: credits::load_features(state, signed_in).await,
        brand: brand.unwrap_or_else(|error| {
            tracing::warn!(%error, "The open brand was not read.");
            OpenBrand::default()
        }),
    }
}
