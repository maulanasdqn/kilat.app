use serde::{Deserialize, Serialize};

use super::brand_profile::{BrandProfile, SetupStep};
use super::brand_site::find_language;
use super::brand_site::LANGUAGES;

const ENGLISH: &str = "English";
const ENGLISH_CODE: &str = "en";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BrandWriting {
    pub language: String,
    pub asked: Vec<String>,
}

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
        "US" | "GB" | "IE" | "MT" | "AU" | "NZ" => &["en"],
        _ => &[],
    }
}

fn find_buyer_language(countries: &[String], site_language: Option<&str>) -> &'static str {
    let site_language = site_language.and_then(find_language);
    let Some(first) = countries.first() else {
        return site_language.unwrap_or(ENGLISH_CODE);
    };
    let spoken = list_languages(first);
    let own = site_language.filter(|code| spoken.contains(code));
    own.or_else(|| spoken.first().copied())
        .unwrap_or(ENGLISH_CODE)
}

fn find_language_name(code: &str) -> &'static str {
    let mut names = LANGUAGES.iter();
    let found = names.find(|(known, _)| *known == code);
    found.map_or(ENGLISH, |(_, name)| *name)
}

pub fn find_post_language(countries: &[String], site_language: Option<&str>) -> &'static str {
    find_language_name(find_buyer_language(countries, site_language))
}

impl BrandProfile {
    pub fn find_writing_code(&self) -> &'static str {
        let chosen = self.writing.as_ref();
        let chosen = chosen.and_then(|writing| find_language(&writing.language));
        let site_language = self.details.language.as_deref();
        chosen.unwrap_or_else(|| find_buyer_language(&self.countries, site_language))
    }

    pub fn find_writing_name(&self) -> &'static str {
        find_language_name(self.find_writing_code())
    }

    pub fn find_shown_code(&self) -> Option<&'static str> {
        let is_known = self.writing.is_some() || self.details.language.is_some();
        let has_code = is_known || !self.countries.is_empty();
        has_code.then(|| self.find_writing_code())
    }

    pub fn find_wanted_code(&self) -> Option<&'static str> {
        let writing = self.writing.as_ref()?;
        let first = self.countries.first()?;
        let spoken = list_languages(first);
        let is_quiet = writing.asked.contains(first) || spoken.contains(&self.find_writing_code());
        spoken.first().copied().filter(|_| !is_quiet)
    }

    pub fn build_writing(&self, code: &str) -> BrandWriting {
        let old = self.writing.clone().unwrap_or_default();
        let is_same = self.find_writing_code() == code;
        let mut asked = if is_same { old.asked } else { Vec::new() };
        let first = self.countries.first();
        asked.extend(first.filter(|first| !asked.contains(first)).cloned());
        BrandWriting {
            language: code.to_string(),
            asked,
        }
    }

    pub fn build_first_writing(&self) -> Option<BrandWriting> {
        let is_open = self.writing.is_none() && self.details.step == SetupStep::Done;
        is_open.then(|| self.build_writing(self.find_writing_code()))
    }
}

#[cfg(test)]
#[path = "post_language_tests.rs"]
mod tests;
