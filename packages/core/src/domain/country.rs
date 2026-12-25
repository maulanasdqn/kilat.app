use serde::Serialize;

use super::error::DomainError;

pub const MAX_COUNTRIES: usize = 3;
pub const INDONESIA: &str = "ID";
const INDONESIA_CURRENCY: &str = "IDR";
pub const INDONESIA_SOURCES: [&str; 2] = ["tokopedia", "lazada"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct Country {
    pub code: &'static str,
    pub name: &'static str,
}

const fn build_country(code: &'static str, name: &'static str) -> Country {
    Country { code, name }
}

pub const COUNTRIES: [Country; 33] = [
    build_country("US", "United States"),
    build_country("AT", "Austria"),
    build_country("BE", "Belgium"),
    build_country("BG", "Bulgaria"),
    build_country("HR", "Croatia"),
    build_country("CY", "Cyprus"),
    build_country("CZ", "Czechia"),
    build_country("DK", "Denmark"),
    build_country("EE", "Estonia"),
    build_country("FI", "Finland"),
    build_country("FR", "France"),
    build_country("DE", "Germany"),
    build_country("GR", "Greece"),
    build_country("HU", "Hungary"),
    build_country("IE", "Ireland"),
    build_country("IT", "Italy"),
    build_country("LV", "Latvia"),
    build_country("LT", "Lithuania"),
    build_country("LU", "Luxembourg"),
    build_country("MT", "Malta"),
    build_country("NL", "Netherlands"),
    build_country("PL", "Poland"),
    build_country("PT", "Portugal"),
    build_country("RO", "Romania"),
    build_country("SK", "Slovakia"),
    build_country("SI", "Slovenia"),
    build_country("ES", "Spain"),
    build_country("SE", "Sweden"),
    build_country("GB", "United Kingdom"),
    build_country("CA", "Canada"),
    build_country("AU", "Australia"),
    build_country("NZ", "New Zealand"),
    build_country(INDONESIA, "Indonesia"),
];

pub fn find_country(code: &str) -> Option<Country> {
    let code = code.trim();
    let mut countries = COUNTRIES.into_iter();
    countries.find(|country| country.code.eq_ignore_ascii_case(code))
}

pub fn validate_country(code: &str) -> Result<Country, DomainError> {
    find_country(code).ok_or_else(|| {
        DomainError::InvalidInput(format!(
            "kilat does not know the country \"{code}\". Send a code of 2 letters, for example US."
        ))
    })
}

pub fn validate_countries<'a>(
    codes: impl Iterator<Item = &'a str>,
) -> Result<Vec<String>, DomainError> {
    let mut found: Vec<String> = Vec::new();
    for code in codes {
        let country = validate_country(code)?.code.to_string();
        if !found.contains(&country) {
            found.push(country);
        }
    }
    if found.len() > MAX_COUNTRIES {
        return Err(DomainError::InvalidInput(format!(
            "You chose {} countries. Choose up to {MAX_COUNTRIES}.",
            found.len()
        )));
    }
    Ok(found)
}

pub fn find_late_currency(countries: &[String]) -> Option<String> {
    countries.is_empty().then(|| INDONESIA_CURRENCY.to_string())
}

pub fn list_closed_sources(countries: &[String], source: Option<&str>) -> Vec<String> {
    let has_indonesia = countries.iter().any(|code| code == INDONESIA);
    let is_asked = source.is_some_and(|name| INDONESIA_SOURCES.contains(&name));
    if has_indonesia || (countries.is_empty() && is_asked) {
        return Vec::new();
    }
    INDONESIA_SOURCES.map(str::to_string).to_vec()
}

#[cfg(test)]
#[path = "country_tests.rs"]
mod tests;
