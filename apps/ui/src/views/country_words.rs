use crate::api::brand_types::Country;
use crate::views::format::format_noun_count;

const NAMES_WITH_ARTICLE: [&str; 3] = ["United States", "United Kingdom", "Netherlands"];

pub fn format_country(name: &str) -> String {
    if NAMES_WITH_ARTICLE.contains(&name) {
        return format!("the {name}");
    }
    name.to_string()
}

pub fn format_countries(countries: &[Country]) -> String {
    let names: Vec<String> = countries
        .iter()
        .map(|country| format_country(&country.name))
        .collect();
    match names.as_slice() {
        [] => "all countries".to_string(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

pub fn format_country_action(picked: &[Country]) -> String {
    if picked.len() < 2 {
        return format!("Show ads in {}", format_countries(picked));
    }
    format!("Show ads in {} countries", picked.len())
}

pub fn format_few_ads(total: i64, countries: &[Country]) -> String {
    let count = format_noun_count(total, "ad");
    let verb = if total == 1 { "fits" } else { "fit" };
    format!("Only {count} {verb} in {}", format_countries(countries))
}

pub fn find_countries(codes: &[String], known: &[Country]) -> Vec<Country> {
    codes
        .iter()
        .filter_map(|code| known.iter().find(|country| country.code == *code))
        .cloned()
        .collect()
}

pub fn format_country_code(code: &str, known: &[Country]) -> String {
    let found = known.iter().find(|country| country.code == code);
    found.map_or(code, |country| &country.name).to_string()
}

pub fn list_country_matches(countries: &[Country], search: &str) -> Vec<Country> {
    let text = search.trim().to_lowercase();
    let is_match = |country: &&Country| {
        country.name.to_lowercase().contains(&text) || country.code.to_lowercase() == text
    };
    countries.iter().filter(is_match).cloned().collect()
}

#[cfg(test)]
#[path = "country_words_tests.rs"]
mod tests;
