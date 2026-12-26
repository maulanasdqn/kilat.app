use super::brand_profile::{BrandDetails, SetupStep};
use super::own_words::find_own_words;
use super::product_type::build_top_types;

const TITLE_ENDS: [&str; 5] = [" | ", " - ", " \u{2013} ", " \u{2014} ", ": "];
const OFFER_ITEMS: usize = 3;

pub const LANGUAGES: [(&str, &str); 12] = [
    ("en", "English"),
    ("id", "Indonesian"),
    ("de", "German"),
    ("fr", "French"),
    ("es", "Spanish"),
    ("it", "Italian"),
    ("nl", "Dutch"),
    ("pt", "Portuguese"),
    ("pl", "Polish"),
    ("sv", "Swedish"),
    ("da", "Danish"),
    ("fi", "Finnish"),
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteItem {
    pub title: String,
    pub kind: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SiteProfile {
    pub name: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub language: Option<String>,
    pub country: Option<String>,
    pub logo_url: Option<String>,
    pub colors: Vec<String>,
    pub items: Vec<SiteItem>,
    pub texts: Vec<String>,
    pub pictures: Vec<String>,
}

pub fn find_language(code: &str) -> Option<&'static str> {
    let short = code.split(['-', '_']).next()?.to_lowercase();
    let mut languages = LANGUAGES.iter();
    languages
        .find(|(known, _)| *known == short)
        .map(|(known, _)| *known)
}

pub fn build_domain_name(domain: &str) -> String {
    let bare = domain.trim_start_matches("www.");
    let label = bare.split('.').next().unwrap_or(bare);
    let words = label.split('-').filter(|word| !word.is_empty());
    let words = words.map(|word| {
        let (first, rest) = word.split_at(1);
        format!("{}{rest}", first.to_uppercase())
    });
    words.collect::<Vec<_>>().join(" ")
}

impl SiteProfile {
    fn find_name(&self, domain: &str) -> String {
        if let Some(name) = &self.name {
            return name.clone();
        }
        let key = build_domain_name(domain).to_lowercase().replace(' ', "");
        let title = self.title.as_deref().unwrap_or_default();
        let mut parts = vec![title];
        for end in TITLE_ENDS {
            parts = parts.into_iter().flat_map(|part| part.split(end)).collect();
        }
        let is_name = |part: &&str| {
            let letters = part.chars().filter(|letter| letter.is_alphanumeric());
            letters.collect::<String>().to_lowercase() == key
        };
        let found = parts
            .into_iter()
            .find(is_name)
            .map(|part| part.trim().to_string());
        found.unwrap_or_else(|| build_domain_name(domain))
    }

    fn find_offer(&self) -> String {
        if let Some(text) = &self.description {
            return text.clone();
        }
        let titles = self.items.iter().take(OFFER_ITEMS);
        let titles: Vec<&str> = titles.map(|item| item.title.trim()).collect();
        titles.join(", ")
    }

    fn find_product_types(&self) -> Vec<String> {
        let items = self.items.iter();
        let of_items = build_top_types(items.flat_map(|item| {
            [Some(item.title.as_str()), item.kind.as_deref()]
                .into_iter()
                .flatten()
        }));
        if !of_items.is_empty() {
            return of_items;
        }
        let texts = [self.title.as_deref(), self.description.as_deref()];
        build_top_types(texts.into_iter().flatten())
    }

    pub fn build_details(&self, domain: &str) -> BrandDetails {
        let product_types = self.find_product_types();
        let titles = self.items.iter().map(|item| item.title.as_str());
        BrandDetails {
            step: SetupStep::Check,
            is_service: product_types.is_empty() && self.items.is_empty(),
            name: self.find_name(domain),
            website: Some(domain.trim_start_matches("www.").to_string()),
            offer: self.find_offer(),
            language: self
                .language
                .as_deref()
                .and_then(find_language)
                .map(str::to_string),
            logo_url: self.logo_url.clone(),
            colors: self.colors.clone(),
            own_words: find_own_words(titles, &product_types),
            product_types,
            ..BrandDetails::default()
        }
        .build_clean()
    }
}

pub fn build_told_details(name: &str, offer: &str) -> BrandDetails {
    let product_types = build_top_types(std::iter::once(offer));
    BrandDetails {
        step: SetupStep::Check,
        name: name.to_string(),
        offer: offer.to_string(),
        is_service: product_types.is_empty(),
        product_types,
        ..BrandDetails::default()
    }
    .build_clean()
}

#[cfg(test)]
#[path = "brand_site_tests.rs"]
mod tests;
