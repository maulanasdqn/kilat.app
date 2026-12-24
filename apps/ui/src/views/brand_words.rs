use crate::api::brand_types::FollowedBrand;
use crate::views::format::format_noun_count;

const NEW_DAYS: &str = "30 days";

pub fn format_brand_facts(row: &FollowedBrand) -> String {
    let mut facts = Vec::new();
    if row.ad_count == 0 {
        facts.push("No ad found yet".to_string());
    } else {
        facts.push(format_noun_count(row.ad_count, "ad"));
    }
    if let Some(days) = row.longest_days.filter(|days| *days > 0) {
        facts.push(format!(
            "the longest for {}",
            format_noun_count(days, "day")
        ));
    }
    if let Some(count) = row.launch_count.filter(|count| *count > 0) {
        let products = format_noun_count(count, "new product");
        facts.push(format!("{products} in {NEW_DAYS}"));
    }
    facts.join(", ")
}

pub fn find_shop_address(search: &str) -> Option<String> {
    let text = search.trim().to_lowercase();
    let bare = text
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .split('/')
        .next()?
        .to_string();
    let has_end = bare.rsplit_once('.').is_some_and(|(name, end)| {
        !name.is_empty() && end.len() > 1 && end.chars().all(char::is_alphabetic)
    });
    (has_end && !bare.contains(' ')).then_some(bare)
}

pub fn has_brand_words(row: &FollowedBrand, search: &str) -> bool {
    let domain = row.landing_domain.as_deref().unwrap_or_default();
    let text = format!("{} {domain}", row.brand).to_lowercase();
    let search = find_shop_address(search).unwrap_or_else(|| search.to_lowercase());
    search.split_whitespace().all(|word| text.contains(word))
}

#[cfg(test)]
#[path = "brand_words_tests.rs"]
mod tests;
