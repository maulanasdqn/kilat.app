use super::brand_site::LANGUAGES;

const ENGLISH: &str = "English";

fn list_languages(country: &str) -> &'static [&'static str] {
    match country {
        "DE" | "AT" => &["de"],
        "FR" => &["fr"],
        "ES" => &["es"],
        "IT" => &["it"],
        "NL" => &["nl"],
        "BE" => &["nl", "fr"],
        "LU" => &["fr", "de"],
        "PT" => &["pt"],
        "PL" => &["pl"],
        "SE" => &["sv"],
        "DK" => &["da"],
        "FI" => &["fi", "sv"],
        "ID" => &["id"],
        "CA" => &["en", "fr"],
        _ => &["en"],
    }
}

pub fn find_post_language(countries: &[String], brand_language: Option<&str>) -> &'static str {
    let first = countries.first().map(String::as_str);
    let spoken = first.map(list_languages).unwrap_or_default();
    let own = brand_language.filter(|code| spoken.is_empty() || spoken.contains(code));
    let code = own.or_else(|| spoken.first().copied()).unwrap_or("en");
    let mut names = LANGUAGES.iter();
    let found = names.find(|(known, _)| *known == code);
    found.map_or(ENGLISH, |(_, name)| *name)
}

#[cfg(test)]
#[path = "post_language_tests.rs"]
mod tests;
