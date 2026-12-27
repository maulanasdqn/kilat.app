use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::site_socials::{list_social_links, SocialLink};

const SIGN_ROWS: &str = include_str!("stack_signs.tsv");
const EXTENSION_PATH: &str = "cdn.shopify.com/extensions/";
const MAX_APPS: usize = 40;
const MAX_THEME_CHARS: usize = 60;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SiteStack {
    pub theme: Option<String>,
    pub apps: Vec<String>,
    pub pixels: Vec<String>,
    pub socials: Vec<SocialLink>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct SiteTrace {
    #[serde(default)]
    pub script_urls: Vec<String>,
    #[serde(default)]
    pub marks: Vec<String>,
    #[serde(default)]
    pub pixel_keys: Vec<String>,
    #[serde(default)]
    pub social_urls: Vec<String>,
    #[serde(default)]
    pub theme: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SignGroup {
    App,
    Pixel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SignPlace {
    Host,
    Mark,
    Key,
    Client,
    Extension,
}

struct StackSign {
    group: SignGroup,
    place: SignPlace,
    sign: &'static str,
    name: &'static str,
}

fn read_sign_row(row: &'static str) -> Option<StackSign> {
    let mut parts = row.split('\t');
    let group = match parts.next()? {
        "app" => SignGroup::App,
        "pixel" => SignGroup::Pixel,
        _ => return None,
    };
    let place = match parts.next()? {
        "host" => SignPlace::Host,
        "mark" => SignPlace::Mark,
        "key" => SignPlace::Key,
        "client" => SignPlace::Client,
        "extension" => SignPlace::Extension,
        _ => return None,
    };
    let sign = parts.next()?;
    let name = parts.next()?;
    Some(StackSign {
        group,
        place,
        sign,
        name,
    })
}

fn list_signs() -> Vec<StackSign> {
    SIGN_ROWS.lines().filter_map(read_sign_row).collect()
}

fn has_pixel_key(pixel_key: &str, sign: &str) -> bool {
    let keys = pixel_key.split(':').nth(1).unwrap_or_default();
    keys.split('|').any(|key| key == sign)
}

fn is_sign_match(sign: &StackSign, trace: &SiteTrace, handles: &[String]) -> bool {
    let text = sign.sign;
    match sign.place {
        SignPlace::Host => trace.script_urls.iter().any(|url| url.contains(text)),
        SignPlace::Mark => trace.marks.iter().any(|mark| mark == text),
        SignPlace::Client => trace
            .pixel_keys
            .iter()
            .any(|key| key.split(':').next() == Some(text)),
        SignPlace::Key => trace.pixel_keys.iter().any(|key| has_pixel_key(key, text)),
        SignPlace::Extension => handles.iter().any(|handle| handle == text),
    }
}

pub fn find_extension_handle(url: &str) -> Option<String> {
    let rest = url.split(EXTENSION_PATH).nth(1)?;
    let folder = rest.split('/').nth(1)?;
    let is_number = |word: &&str| word.chars().all(|letter| letter.is_ascii_digit());
    let words: Vec<&str> = folder
        .split('-')
        .take_while(|word| !is_number(word))
        .collect();
    Some(words.join("-")).filter(|handle| !handle.is_empty())
}

pub fn format_handle_name(handle: &str) -> String {
    let text = handle.replace(['-', '_'], " ");
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn find_theme(trace: &SiteTrace) -> Option<String> {
    let theme = trace.theme.as_deref().map(str::trim)?;
    let theme: String = theme.chars().take(MAX_THEME_CHARS).collect();
    Some(theme).filter(|theme| !theme.is_empty())
}

pub fn build_site_stack(trace: &SiteTrace) -> SiteStack {
    let handles: Vec<String> = trace
        .script_urls
        .iter()
        .filter_map(|url| find_extension_handle(url))
        .collect();
    let signs = list_signs();
    let list_names = |group: SignGroup| -> BTreeSet<String> {
        let found = signs.iter().filter(|sign| sign.group == group);
        let found = found.filter(|sign| is_sign_match(sign, trace, &handles));
        found.map(|sign| sign.name.to_string()).collect()
    };
    let known: Vec<&str> = signs
        .iter()
        .filter(|sign| sign.place == SignPlace::Extension)
        .map(|sign| sign.sign)
        .collect();
    let mut apps = list_names(SignGroup::App);
    let unknown = handles
        .iter()
        .filter(|handle| !known.contains(&handle.as_str()));
    apps.extend(unknown.map(|handle| format_handle_name(handle)));
    SiteStack {
        theme: find_theme(trace),
        apps: apps.into_iter().take(MAX_APPS).collect(),
        pixels: list_names(SignGroup::Pixel).into_iter().collect(),
        socials: list_social_links(&trace.social_urls),
    }
}

#[cfg(test)]
#[path = "site_stack_tests.rs"]
mod tests;
