use super::brand_site::SiteProfile;
use super::error::DomainError;
use super::port::Result;
use super::project_card::{CardFields, ProjectCard};

const FREE_MAIL: &str = include_str!("free_mail.tsv");
const STATE_CODES: &str = "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI \
    MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY PR";
const OPEN_ENDINGS: [&str; 15] = [
    "ai", "app", "cc", "co", "fm", "gg", "io", "ly", "me", "sh", "so", "to", "tv", "vc", "ws",
];
const US_ENDINGS: [&str; 4] = ["us", "gov", "edu", "mil"];
const PRIVATE_ENDINGS: [&str; 4] = [".local", ".internal", ".localhost", ".svc"];
const SOCIAL_HOSTS: [&str; 6] = [
    "facebook.com",
    "instagram.com",
    "linkedin.com",
    "tiktok.com",
    "x.com",
    "youtube.com",
];
const LONGEST_HOST: usize = 253;
const ZIP_LENGTH: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanyPlace {
    InUs,
    Other,
    Unknown,
}

#[must_use]
pub fn find_website(address: &str) -> Option<String> {
    let (_, host) = address.trim().rsplit_once('@')?;
    let host = host.to_lowercase();
    (!is_free_mail(&host) && host.contains('.')).then_some(host)
}

pub fn is_free_mail(host: &str) -> bool {
    FREE_MAIL.lines().any(|line| line == host)
}

fn is_own_host(host: &str) -> bool {
    let is_letter = |sign: char| sign.is_ascii_alphanumeric() || sign == '.' || sign == '-';
    let ending = host.rsplit_once('.').map(|(_, ending)| ending);
    let has_ending = ending.is_some_and(|ending| {
        ending.len() > 1 && ending.contains(|sign: char| sign.is_ascii_alphabetic())
    });
    let is_private = PRIVATE_ENDINGS.iter().any(|ending| host.ends_with(ending));
    let short = host.strip_prefix("www.").unwrap_or(host);
    let is_shared = SOCIAL_HOSTS.contains(&short) || is_free_mail(short);
    let is_whole = has_ending && !host.starts_with(['.', '-']) && !host.contains("..");
    is_whole
        && host.len() <= LONGEST_HOST
        && host.chars().all(is_letter)
        && !is_private
        && !is_shared
}

pub fn read_website(text: &str) -> Result<String> {
    let text = text.trim().to_lowercase();
    let rest = text.split_once("://").map_or(&*text, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if text.is_empty() || is_own_host(host) {
        return Ok(host.to_string());
    }
    let text = "Write the address of their own website, such as fernhotel.com.";
    Err(DomainError::InvalidInput(text.to_string()))
}

impl CardFields {
    pub fn find_website(&self) -> Option<String> {
        match &self.website {
            Some(website) => (!website.is_empty()).then(|| website.clone()),
            None => find_website(&self.email),
        }
    }

    pub fn has_open_website(&self) -> bool {
        self.website.is_none() && find_website(&self.email).is_none()
    }
}

impl ProjectCard {
    #[must_use]
    pub fn build_shown(self) -> Self {
        let fields = CardFields {
            website: self.fields.find_website(),
            ..self.fields
        };
        Self { fields, ..self }
    }
}

fn is_zip(word: &str) -> bool {
    let first = word.split('-').next().unwrap_or_default();
    first.len() == ZIP_LENGTH && first.chars().all(|sign| sign.is_ascii_digit())
}

fn has_us_address(text: &str) -> bool {
    let words = text.split(|sign: char| sign.is_whitespace() || sign == ',');
    let words: Vec<&str> = words
        .map(|word| word.trim_matches(['.', ';', '(', ')']))
        .filter(|word| !word.is_empty())
        .collect();
    let is_state = |word: &str| STATE_CODES.split_whitespace().any(|code| code == word);
    let mut pairs = words.windows(2);
    pairs.any(|pair| is_state(pair[0]) && is_zip(pair[1]))
}

impl CompanyPlace {
    #[must_use]
    pub fn find_by_address(address: &str) -> Self {
        let address = address.to_lowercase();
        let ending = address.rsplit('.').next().unwrap_or_default();
        if US_ENDINGS.contains(&ending) {
            return Self::InUs;
        }
        if ending.len() == 2 && !OPEN_ENDINGS.contains(&ending) {
            return Self::Other;
        }
        Self::Unknown
    }

    #[must_use]
    pub fn find_by_fields(fields: &CardFields) -> Self {
        Self::find((&fields.email, fields.find_website().as_deref()), None)
    }

    #[must_use]
    pub fn find((address, website): (&str, Option<&str>), site: Option<&SiteProfile>) -> Self {
        let by_address = match Self::find_by_address(address) {
            Self::Unknown => website.map_or(Self::Unknown, Self::find_by_address),
            place => place,
        };
        let Some(site) = site.filter(|_| by_address == Self::Unknown) else {
            return by_address;
        };
        let texts = site.texts.join(" ");
        if has_us_address(&texts) || site.country.as_deref() == Some("US") {
            return Self::InUs;
        }
        Self::Unknown
    }
}

#[cfg(test)]
#[path = "company_place_tests.rs"]
mod tests;
