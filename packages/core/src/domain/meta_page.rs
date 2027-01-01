use url::Url;

use super::site_socials::SocialLink;
use super::source_search::SearchTopic;

pub const META_PAGE_SOURCE: &str = "meta_page";
pub const FACEBOOK_PAGE_SOURCE: &str = "facebook_page";
const FACEBOOK_NETWORK: &str = "Facebook";
const FACEBOOK_HOST: &str = "facebook.com";
const MAX_HANDLE_CHARS: usize = 80;
const OTHER_PATHS: [&str; 8] = [
    "profile.php",
    "pages",
    "people",
    "groups",
    "events",
    "watch",
    "share",
    "sharer.php",
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShopPage {
    pub handle: Option<String>,
    pub page_id: Option<String>,
    pub tiktok_handle: Option<String>,
}

fn is_facebook_host(host: &str) -> bool {
    host == FACEBOOK_HOST || host.ends_with(&format!(".{FACEBOOK_HOST}"))
}

fn is_handle(text: &str) -> bool {
    let is_handle_char = |letter: char| letter.is_ascii_alphanumeric() || letter == '.';
    !text.is_empty() && text.len() <= MAX_HANDLE_CHARS && text.chars().all(is_handle_char)
}

pub fn find_facebook_handle(socials: &[SocialLink]) -> Option<String> {
    let link = socials
        .iter()
        .find(|link| link.network == FACEBOOK_NETWORK)?;
    let url = Url::parse(&link.url).ok()?;
    if !is_facebook_host(url.host_str()?) {
        return None;
    }
    let handle = url.path_segments()?.next()?.to_lowercase();
    let is_other = OTHER_PATHS.contains(&handle.as_str());
    (is_handle(&handle) && !is_other).then_some(handle)
}

pub fn is_page_id(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_HANDLE_CHARS && text.chars().all(|c| c.is_ascii_digit())
}

pub fn build_page_topics(page: &ShopPage, country: &str) -> Vec<SearchTopic> {
    let page_id = page.page_id.as_deref().filter(|id| is_page_id(id));
    if let Some(id) = page_id {
        return vec![SearchTopic::build(META_PAGE_SOURCE, id, Some(country))];
    }
    let handle = page.handle.as_deref();
    let build = |handle| SearchTopic::build(FACEBOOK_PAGE_SOURCE, handle, None);
    handle.map(build).into_iter().collect()
}

#[cfg(test)]
#[path = "meta_page_tests.rs"]
mod tests;
