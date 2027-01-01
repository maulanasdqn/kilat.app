use serde::{Deserialize, Serialize};

use super::brand_site::SiteProfile;
use super::company_place::{find_website, is_free_mail, CompanyPlace};
use super::shop::list_domain_forms;

const GENERAL_NAMES: &str = include_str!("general_names.tsv");
const CLOSED_NAMES: &str = include_str!("closed_names.tsv");
const SILENT_NAMES: [&str; 4] = ["noreply", "donotreply", "mailerdaemon", "example"];
const UNWANTED_MAIL: [&str; 3] = ["unsolicited", "solicitation", "advertis"];
const MAIL_WORDS: [&str; 5] = ["email", "e-mail", "address", "message", "contact"];
const OPT_OUT_WORDS: [&str; 7] = [
    "not use",
    "not be used",
    "not send",
    "not to send",
    "no unsolicited",
    "prohibit",
    "not accept",
];
const GIVEN_WORDS: [&str; 2] = ["not give, sell", "not transfer addresses"];
const OWN_PROMISES: [&str; 6] = [
    "we do not",
    "we don't",
    "we will not",
    "we won't",
    "we never",
    "we will never",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ContactPage {
    Contact,
    Home,
    About,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundAddress {
    pub address: String,
    pub page: ContactPage,
    pub page_url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CompanySite {
    pub host: Option<String>,
    pub name: Option<String>,
    pub country: Option<String>,
    pub addresses: Vec<FoundAddress>,
    pub texts: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContactFind {
    Found(FoundAddress),
    Missing,
    Closed,
    Abroad,
}

fn has_line(rows: &str, name: &str) -> bool {
    rows.lines().any(|row| row == name)
}

fn find_name_place(address: &str) -> Option<usize> {
    let (name, _) = address.split_once('@')?;
    let name = name.split('+').next().unwrap_or(name);
    let name: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
    let is_silent = SILENT_NAMES.iter().any(|silent| name.contains(silent));
    if name.is_empty() || is_silent || has_line(CLOSED_NAMES, &name) {
        return None;
    }
    let place = GENERAL_NAMES.lines().position(|row| row == name);
    Some(place.unwrap_or(usize::MAX))
}

fn has_opt_out(text: &str) -> bool {
    let text = text.to_lowercase().replace('\u{2019}', "'");
    let has_any = |words: &[&str]| words.iter().any(|word| text.contains(word));
    if has_any(&GIVEN_WORDS) && has_any(&["address"]) {
        return true;
    }
    let is_own_promise = OWN_PROMISES.iter().any(|promise| {
        let rest = text.split_once(promise).map(|(_, rest)| rest.trim_start());
        rest.is_some_and(|rest| !rest.starts_with("accept"))
    });
    has_any(&UNWANTED_MAIL) && has_any(&MAIL_WORDS) && has_any(&OPT_OUT_WORDS) && !is_own_promise
}

impl CompanySite {
    fn is_own_address(&self, address: &str, domain: &str) -> bool {
        let Some((_, host)) = address.rsplit_once('@') else {
            return false;
        };
        if is_free_mail(host) {
            return true;
        }
        let hosts = [Some(domain), self.host.as_deref()].into_iter().flatten();
        let mut hosts = hosts.map(|own| own.trim_start_matches("www."));
        hosts.any(|own| own == host || own.ends_with(&format!(".{host}")))
    }

    fn find_place(&self, domain: &str) -> CompanyPlace {
        let site = SiteProfile {
            country: self.country.clone(),
            texts: self.texts.clone(),
            ..SiteProfile::default()
        };
        CompanyPlace::find(("", Some(domain)), Some(&site))
    }

    #[must_use]
    pub fn find_contact(&self, domain: &str) -> ContactFind {
        if self.find_place(domain) == CompanyPlace::Other {
            return ContactFind::Abroad;
        }
        if self.texts.iter().any(|text| has_opt_out(text)) {
            return ContactFind::Closed;
        }
        let own = self.addresses.iter();
        let own = own.filter(|found| self.is_own_address(&found.address, domain));
        let places = own.filter_map(|found| Some((find_name_place(&found.address)?, found)));
        let best = places.min_by_key(|(place, found)| {
            let is_free = find_website(&found.address).is_none();
            (*place == usize::MAX, is_free, *place)
        });
        best.map_or(ContactFind::Missing, |(_, found)| {
            ContactFind::Found(found.clone())
        })
    }
}

#[must_use]
pub fn build_site_name(domain: &str) -> String {
    let host = domain.trim_start_matches("www.");
    let name = host.split('.').next().unwrap_or(host).replace('-', " ");
    let mut letters = name.chars();
    letters.next().map_or(name.clone(), |first| {
        first.to_uppercase().collect::<String>() + letters.as_str()
    })
}

#[must_use]
pub fn is_known_abroad(country: Option<&str>, domain: &str) -> bool {
    let is_other = CompanyPlace::find_by_address(domain) == CompanyPlace::Other;
    is_other || country.is_some_and(|country| !country.is_empty() && country != "US")
}

#[must_use]
pub fn is_same_site(website: Option<&str>, domain: &str) -> bool {
    website.is_some_and(|website| list_domain_forms(domain).iter().any(|form| form == website))
}

#[cfg(test)]
#[path = "company_contact_tests.rs"]
mod tests;
