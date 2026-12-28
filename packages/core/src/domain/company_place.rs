use super::brand_site::SiteProfile;

const FREE_MAIL: &str = include_str!("free_mail.tsv");
const STATE_CODES: &str = "AL AK AZ AR CA CO CT DE DC FL GA HI ID IL IN IA KS KY LA ME MD MA MI \
    MN MS MO MT NE NV NH NJ NM NY NC ND OH OK OR PA RI SC SD TN TX UT VT VA WA WV WI WY PR";
const OPEN_ENDINGS: [&str; 15] = [
    "ai", "app", "cc", "co", "fm", "gg", "io", "ly", "me", "sh", "so", "to", "tv", "vc", "ws",
];
const US_ENDINGS: [&str; 4] = ["us", "gov", "edu", "mil"];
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
    let is_free = FREE_MAIL.lines().any(|line| line == host);
    (!is_free && host.contains('.')).then_some(host)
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
    pub fn find(address: &str, site: Option<&SiteProfile>) -> Self {
        let by_address = Self::find_by_address(address);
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
