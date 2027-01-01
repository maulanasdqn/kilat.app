use crate::api::ad_types::Ad;
use crate::api::brand_types::Country;
use crate::api::media::build_small_source;
use crate::views::country_words::find_countries;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;

const IMAGE_PREFIX: &str = "https://tpc.googlesyndication.com/";
pub const ADDED_SOURCE: &str = "added";
const LIVE_ONLY_SOURCE: &str = "meta_ads";
const GOOGLE_SOURCE: &str = "google_ads";
const FRESH_DAYS: i64 = 3;

pub fn find_ad_image(ad: &Ad) -> Option<String> {
    let legacy = ad
        .body
        .clone()
        .filter(|body| body.starts_with(IMAGE_PREFIX));
    ad.image_source().or(legacy)
}

pub fn find_small_image(ad: &Ad) -> Option<String> {
    find_ad_image(ad).map(build_small_source)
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

pub fn format_brand_days(ad: &Ad) -> String {
    let brand = find_ad_brand(ad);
    match ad.days_running.filter(|days| *days > 0) {
        Some(days) => format!("{brand}, {}", format_noun_count(days, "day")),
        None => brand,
    }
}

pub fn is_seen_live(ad: &Ad) -> bool {
    let is_fresh = ad.days_since_seen.is_some_and(|days| days < FRESH_DAYS);
    let has_last_day = ad.source == GOOGLE_SOURCE && ad.started_at.is_some();
    is_fresh && (ad.source == LIVE_ONLY_SOURCE || has_last_day)
}

pub fn format_added_day(ad: &Ad) -> String {
    let day = format_date(&ad.created_at);
    day.map_or_else(
        || "You added this".to_string(),
        |day| format!("You added this on {day}"),
    )
}

pub fn format_added_line(ad: &Ad) -> String {
    let day = format_added_day(ad);
    match &ad.brand {
        Some(brand) => format!("{brand}. {day}"),
        None => day,
    }
}

pub fn find_ad_state(ad: &Ad) -> Option<String> {
    if ad.source == ADDED_SOURCE {
        return None;
    }
    let day = format_date(ad.last_seen_at.as_deref()?)?;
    if !is_seen_live(ad) {
        return Some(format!("Last checked on {day}"));
    }
    if ad.days_since_seen == Some(0) {
        return Some("We saw it live today".to_string());
    }
    Some(format!("We saw it live on {day}"))
}

pub fn format_card_line(ad: &Ad) -> (String, Option<String>) {
    let state = find_ad_state(ad);
    if ad.days_running.is_none_or(|days| days < 1) {
        return (format_ad_run(ad, &[]), state);
    }
    let state = state.map(|state| state.replace("We saw it live", "live"));
    let state = state.map(|state| state.replace("Last checked", "last checked"));
    let brand = find_ad_brand(ad);
    let line = state.map_or(brand.clone(), |state| format!("{brand}, {state}"));
    (line, None)
}

pub fn format_seen_day(ad: &Ad) -> Option<String> {
    if ad.source == ADDED_SOURCE {
        return None;
    }
    let is_live_today = is_seen_live(ad) && ad.days_since_seen == Some(0);
    if is_live_today || ad.live_count > 0 {
        return Some("Live today".to_string());
    }
    let day = format_date(ad.last_seen_at.as_deref()?)?;
    Some(format!("Seen {day}"))
}

pub fn format_ad_place(ad: &Ad, known: &[Country]) -> Option<String> {
    match ad.countries.as_slice() {
        [] => None,
        [_] => {
            let found = find_countries(&ad.countries, known);
            let name = found.first().map(|country| country.name.clone());
            Some(name.unwrap_or_else(|| "1 country".to_string()))
        }
        all => Some(format!("{} countries", all.len())),
    }
}

pub fn format_ad_title(ad: &Ad) -> String {
    if ad.source == GOOGLE_SOURCE && find_ad_text(ad).is_empty() {
        return ad.title.clone();
    }
    format!("“{}”", ad.title)
}

pub fn find_ad_versions(ad: &Ad) -> Option<String> {
    if ad.version_count < 2 {
        return None;
    }
    let total = format_noun_count(ad.version_count, "version");
    Some(match ad.live_count {
        0 => total,
        1 => format!("{total}, 1 runs today"),
        live if live == ad.version_count => format!("{total} run today"),
        live => format!("{total}, {live} run today"),
    })
}

pub fn format_first_found(days: Option<i64>) -> String {
    match days {
        Some(0) => "We first saw this ad today".to_string(),
        Some(days) => format!(
            "We first saw this ad {} ago",
            format_noun_count(days, "day")
        ),
        None => "The source does not show when this ad started".to_string(),
    }
}

pub fn list_ad_places(ad: &Ad) -> Vec<String> {
    let clean = |name: &String| {
        let words: Vec<String> = name
            .to_lowercase()
            .split('_')
            .map(format_capital_word)
            .collect();
        words.join(" ")
    };
    ad.platforms.iter().map(clean).collect()
}

fn format_capital_word(word: &str) -> String {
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
        None if ad.source == ADDED_SOURCE => format_added_line(ad),
        Some(0) => format!("{brand} started this ad{place} on the day we saw it"),
        Some(days) => format!(
            "{brand} {verb} this ad{place} for {}",
            format_noun_count(days, "day")
        ),
        None => format_first_found(ad.days_since_found),
    }
}

#[path = "ad_source.rs"]
pub mod ad_source;

#[cfg(test)]
#[path = "ad_words_tests.rs"]
mod tests;
