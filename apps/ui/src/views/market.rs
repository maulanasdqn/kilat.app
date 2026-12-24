use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::brand_types::Brand;
use crate::api::brand_types::Country;
use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::early::use_early_answers;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::country_words::find_countries;
use crate::views::country_words::format_countries;
use crate::views::paged_list::encode_query_value;

pub const COUNTRIES_PATH: &str = "/countries";
pub const BRAND_PATH: &str = "/brand";

#[derive(Clone, Copy, PartialEq)]
pub struct Market {
    pub chosen: Signal<Option<Vec<Country>>>,
    pub known: Signal<Vec<Country>>,
    pub types: Signal<Vec<String>>,
}

pub fn build_market_view(countries: &[Country]) -> String {
    if countries.is_empty() {
        return String::new();
    }
    let codes: Vec<&str> = countries.iter().map(|found| found.code.as_str()).collect();
    format!("country={}", encode_query_value(&codes.join(",")))
}

pub fn add_view(path: &str, view: &str) -> String {
    if view.is_empty() {
        return path.to_string();
    }
    format!("{path}&{view}")
}

impl Market {
    pub fn list_chosen(&self) -> Vec<Country> {
        (self.chosen)().unwrap_or_default()
    }

    pub fn find_view(&self) -> Option<String> {
        (self.chosen)().map(|countries| build_market_view(&countries))
    }

    pub fn has_source(&self, source: &str) -> bool {
        let chosen = self.list_chosen();
        let is_indonesian = matches!(source, "tokopedia" | "lazada");
        !is_indonesian || chosen.iter().any(|found| found.code == "ID")
    }

    pub fn find_far_place(&self, ad: &Ad) -> Option<String> {
        let chosen = self.list_chosen();
        let places = find_countries(&ad.countries, &(self.known)());
        let is_near = places.iter().any(|place| chosen.contains(place));
        if is_near || places.is_empty() || chosen.is_empty() {
            return None;
        }
        Some(format!("Found in {}", format_countries(&places)))
    }

    pub fn find_ad_place(&self, ad: &Ad) -> Option<String> {
        let places = find_countries(&ad.countries, &(self.known)());
        if places.is_empty() || (places.len() == 1 && places == self.list_chosen()) {
            return None;
        }
        Some(format!("Found in {}", format_countries(&places)))
    }
}

async fn load_market(mut market: Market) -> Result<(), ApiError> {
    let known = fetch_json::<Vec<Country>>(COUNTRIES_PATH).await?;
    market.known.set(known);
    let brand = fetch_json::<Brand>(BRAND_PATH).await?;
    market.types.set(brand.details.product_types);
    market.chosen.set(Some(brand.countries));
    Ok(())
}

pub fn install_market() -> Market {
    let toasts = use_toasts();
    let early = use_early_answers();
    let brand = use_hook(|| early.find::<Brand>(BRAND_PATH));
    let mut market = use_context_provider(|| Market {
        chosen: Signal::new(brand.as_ref().map(|brand| brand.countries.clone())),
        known: Signal::new(early.find(COUNTRIES_PATH).unwrap_or_default()),
        types: Signal::new(brand.map_or_else(Vec::new, |brand| brand.details.product_types)),
    });
    use_hook(move || {
        spawn(async move {
            if let Err(error) = load_market(market).await {
                toasts.show(IconName::CircleAlert, error.to_string());
                market.chosen.set(Some(Vec::new()));
            }
        })
    });
    market
}

pub fn use_market() -> Market {
    use_context::<Market>()
}

#[cfg(test)]
#[path = "market_tests.rs"]
mod tests;
