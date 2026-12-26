use crate::api::ad_types::Ad;
use crate::views::ad_words::format_added_day;
use crate::views::format::format_noun_count;
use crate::views::format::format_source;

const LIBRARIES: [&str; 2] = [
    "facebook.com/ads/library",
    "adstransparency.google.com/advertiser/",
];

pub fn is_ad_link(text: &str) -> bool {
    let text = text.trim();
    if text.contains(char::is_whitespace) {
        return false;
    }
    let bare = ["https://", "http://", "www."];
    let bare = bare.iter().find_map(|start| text.strip_prefix(start));
    let has_path = bare
        .and_then(|rest| rest.split_once('/'))
        .is_some_and(|(host, path)| host.contains('.') && !path.is_empty());
    has_path || LIBRARIES.iter().any(|start| text.starts_with(start))
}

pub fn format_found_run(ad: &Ad) -> String {
    let place = format_source(&ad.source);
    match ad.days_running {
        Some(0) => format!("Started today on {place}"),
        Some(days) if ad.days_since_seen.is_none_or(|seen| seen < 3) => {
            format!("Runs for {} on {place}", format_noun_count(days, "day"))
        }
        Some(days) => format!("Ran for {} on {place}", format_noun_count(days, "day")),
        None => format_added_day(ad),
    }
}

#[cfg(test)]
#[path = "link_words_tests.rs"]
mod tests;
