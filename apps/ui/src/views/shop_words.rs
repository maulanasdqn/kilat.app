use crate::api::brand_types::Country;
use crate::api::shop_types::ShopSummary;
use crate::api::shop_types::WishResult;
use crate::views::country_words::find_countries;
use crate::views::country_words::format_country;
use crate::views::format::format_limit_count;
use crate::views::format::format_noun_count;

const MOST_COUNTRIES: usize = 3;
const DAYS_PER_MONTH: i64 = 30;
const DAYS_PER_YEAR: i64 = 365;
const MONTHS_PER_YEAR: i64 = 12;

pub fn join_words(words: &[String]) -> String {
    match words {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

pub fn format_first_capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + letters.as_str()
    })
}

pub fn find_country_name(shop: &ShopSummary, known: &[Country]) -> Option<String> {
    let found = find_countries(shop.country.as_slice(), known);
    found.first().map(|country| format_country(&country.name))
}

pub fn list_look_countries(
    shop: &ShopSummary,
    (chosen, known): (&[Country], &[Country]),
) -> Vec<Country> {
    let mut countries = find_countries(shop.country.as_slice(), known);
    let others = chosen.iter().filter(|one| !countries.contains(one));
    let others: Vec<Country> = others.cloned().collect();
    countries.extend(others);
    countries.truncate(MOST_COUNTRIES);
    countries
}

pub fn format_shop_news(shop: &ShopSummary) -> Option<String> {
    if shop.launch_count > 0 {
        let noun = if shop.launch_count == 1 {
            "product"
        } else {
            "products"
        };
        let count = format_limit_count(shop.launch_count);
        return Some(format!("{count} new {noun} in 30 days"));
    }
    let count = shop.product_count.filter(|count| *count > 0)?;
    Some(format_noun_count(count, "product"))
}

pub fn format_shop_age(age_days: i64) -> String {
    let years = age_days / DAYS_PER_YEAR;
    let months = (age_days % DAYS_PER_YEAR) / DAYS_PER_MONTH;
    let age = match (years, months) {
        (0, 0) => format_noun_count(age_days.max(1), "day"),
        (0, months) => format!("{months} mo"),
        (years, 0) => format!("{years} yr"),
        (years, months) => format!("{years} yr {} mo", months.min(MONTHS_PER_YEAR - 1)),
    };
    format!("Open {age} or more")
}

pub fn format_all_ads(count: i64) -> String {
    if count == 0 {
        return "no ad found yet".to_string();
    }
    format!("{} in all countries", format_noun_count(count, "ad"))
}

pub fn format_shop_place(shop: &ShopSummary, known: &[Country]) -> Option<String> {
    let country = find_country_name(shop, known);
    let ads = shop.ad_count.map(format_all_ads);
    let parts: Vec<String> = country.into_iter().chain(ads).collect();
    (!parts.is_empty()).then(|| format_first_capital(&parts.join(", ")))
}

pub fn has_wishes(result: &WishResult) -> bool {
    !result.followed.is_empty() || !result.waiting.is_empty()
}

pub fn format_wishes(result: &WishResult) -> String {
    let mut lines = Vec::new();
    if !result.followed.is_empty() {
        lines.push(format!(
            "kilat follows {} now.",
            join_words(&result.followed)
        ));
    }
    if !result.waiting.is_empty() {
        let names = join_words(&result.waiting);
        lines.push(format!(
            "kilat reads {names} now, and then follows it. This can take two minutes."
        ));
    }
    lines.join(" ")
}

#[cfg(test)]
#[path = "shop_words_tests.rs"]
mod tests;
