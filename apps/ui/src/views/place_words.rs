use crate::api::types::PlaceMove;
use crate::api::types::Product;
use crate::api::types::RecentPlaces;
use crate::views::dates::format_date;

pub const CLIMBING: &str = "climbing";
pub const BEST_PLACE: &str = "place";
pub const SALES_NOTE: &str = "Shopify shops do not show how many they sold";
const CLIMBING_TITLE: &str = "Climbing this week";
const PLACE_TITLE: &str = "Best sellers of these shops";
const SHOPIFY: &str = "shopify";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListHead {
    pub title: &'static str,
    pub detail: &'static str,
}

pub fn format_move(change: PlaceMove) -> String {
    match change {
        PlaceMove::Climbed { from, to } => format!("From place {from} to place {to}"),
        PlaceMove::New { place } => format!("New, and already in place {place}"),
    }
}

pub fn format_place(product: &Product) -> Option<String> {
    let place = product.sales_rank?;
    Some(format!("Place {place} in the best sellers of its shop"))
}

pub fn format_recent_places(recent: &RecentPlaces) -> String {
    let place = recent.place;
    let Some(day) = format_date(&recent.since) else {
        return format!("Place {place}");
    };
    if recent.first_place == place {
        return format!("Place {place}, the same as on {day}");
    }
    format!(
        "Place {place} now. On {day} it was in place {}",
        recent.first_place
    )
}

pub fn find_place_head(sort: &str, first: &Product) -> Option<ListHead> {
    let build = |title, detail| Some(ListHead { title, detail });
    if sort == BEST_PLACE {
        return build(PLACE_TITLE, "The place of each product in its own shop");
    }
    if sort != CLIMBING {
        return None;
    }
    if first.place_move.is_some() {
        let detail = "These products moved up in the best sellers of their shop";
        return build(CLIMBING_TITLE, detail);
    }
    if first.sales_rank.is_some() {
        let detail = "None of these products moved up yet. This is the last place kilat read";
        return build(PLACE_TITLE, detail);
    }
    build(
        "Newest",
        "kilat does not know the best sellers of these shops yet",
    )
}

pub fn is_sales_hidden(products: &[Product]) -> bool {
    let is_silent = |product: &Product| product.source == SHOPIFY && product.sold_count.is_none();
    products.iter().all(is_silent)
}

#[cfg(test)]
#[path = "place_words_tests.rs"]
mod tests;
