use crate::api::ad_types::Ad;
use crate::views::format::format_date;
use crate::views::format::format_noun_count;

const IMAGE_PREFIX: &str = "https://tpc.googlesyndication.com/";
const LIVE_ONLY_SOURCE: &str = "meta_ads";
const FRESH_DAYS: i64 = 3;

pub fn find_ad_image(ad: &Ad) -> Option<String> {
    let legacy = ad
        .body
        .clone()
        .filter(|body| body.starts_with(IMAGE_PREFIX));
    ad.image_source().or(legacy)
}

pub fn find_ad_text(ad: &Ad) -> String {
    let text = ad.body.clone().unwrap_or_default();
    if text.starts_with(IMAGE_PREFIX) {
        return String::new();
    }
    text
}

pub fn find_ad_brand(ad: &Ad) -> String {
    ad.brand
        .clone()
        .unwrap_or_else(|| "An unknown brand".to_string())
}

fn is_seen_live(ad: &Ad) -> bool {
    let is_fresh = ad.days_since_seen.is_some_and(|days| days < FRESH_DAYS);
    ad.source == LIVE_ONLY_SOURCE && is_fresh
}

pub fn find_ad_state(ad: &Ad) -> Option<String> {
    let day = format_date(ad.last_seen_at.as_deref()?)?;
    if !is_seen_live(ad) {
        return Some(format!("Last checked on {day}"));
    }
    if ad.days_since_seen == Some(0) {
        return Some("We saw it live today".to_string());
    }
    Some(format!("We saw it live on {day}"))
}

pub fn list_ad_places(ad: &Ad) -> Vec<String> {
    let clean = |name: &String| {
        let words: Vec<String> = name.to_lowercase().split('_').map(raise_first).collect();
        words.join(" ")
    };
    ad.platforms.iter().map(clean).collect()
}

fn raise_first(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + letters.as_str()
    })
}

fn join_names(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => format!(" on {one}"),
        [rest @ .., last] => format!(" on {} and {last}", rest.join(", ")),
    }
}

pub fn format_ad_run(ad: &Ad, places: &[String]) -> String {
    let brand = find_ad_brand(ad);
    let place = join_names(places);
    let verb = if is_seen_live(ad) { "has run" } else { "ran" };
    match ad.days_running {
        Some(0) => format!("{brand} started this ad{place} on the day we saw it"),
        Some(days) => format!(
            "{brand} {verb} this ad{place} for {}",
            format_noun_count(days, "day")
        ),
        None => format!("{brand} {verb} this ad{place}. The source does not show since when"),
    }
}

#[cfg(test)]
#[path = "ad_words_tests.rs"]
mod tests;
