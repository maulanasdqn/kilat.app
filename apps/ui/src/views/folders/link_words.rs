use crate::api::ad_types::Ad;
use crate::views::ad_words::format_added_day;
use crate::views::format::format_noun_count;
use crate::views::format::format_source;

const GOOGLE: &str = "adstransparency.google.com/";
const LIBRARIES: [&str; 2] = ["facebook.com/ads/library", GOOGLE];
const AD_NUMBER: usize = 15;

fn is_library(address: &str) -> bool {
    let has_path = address.contains('/');
    let mut starts = LIBRARIES.iter();
    starts.any(|start| address.starts_with(start) || (has_path && start.starts_with(address)))
}

fn has_ad_number(address: &str) -> bool {
    let (_, creative) = address.split_once("/creative/").unwrap_or_default();
    let is_google = address.starts_with(GOOGLE);
    let text = if is_google { creative } else { address };
    let mut parts = text.split(|letter: char| !letter.is_ascii_digit());
    parts.any(|part| part.len() >= AD_NUMBER)
}

pub fn is_ad_link(text: &str) -> bool {
    let text = text.trim();
    if text.contains(char::is_whitespace) {
        return false;
    }
    let schemes = ["https://", "http://"];
    let scheme = schemes.iter().find_map(|start| text.strip_prefix(start));
    let bare = scheme.unwrap_or(text);
    let short = bare.strip_prefix("www.");
    let address = short.unwrap_or(bare);
    if is_library(address) {
        return has_ad_number(address);
    }
    let is_web = scheme.is_some() || short.is_some();
    let parts = address.split_once('/').filter(|_| is_web);
    parts.is_some_and(|(host, path)| host.contains('.') && !path.is_empty())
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
