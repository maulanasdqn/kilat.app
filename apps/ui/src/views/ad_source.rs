use crate::api::ad_types::Ad;
use crate::views::ad_words::ADDED_SOURCE;
use crate::views::format::format_source;

pub fn format_ad_source(ad: &Ad, place: Option<&str>) -> Option<String> {
    let source = format_source(&ad.source);
    if ad.source == ADDED_SOURCE || matches!(source, "Other" | "CSV") {
        return place.map(str::to_string);
    }
    let Some(place) = place else {
        return Some(format!("Found on {source}"));
    };
    let place = place.trim_start_matches("Found in ");
    Some(format!("Found on {source} in {place}"))
}

pub fn find_other_runner(ad: &Ad, owner: &str) -> Option<String> {
    let brand = ad.brand.as_deref()?.trim();
    let is_same = brand.to_lowercase() == owner.trim().to_lowercase();
    (!brand.is_empty() && !is_same).then(|| format!("Run by {brand}"))
}

#[cfg(test)]
#[path = "ad_source_tests.rs"]
mod tests;
