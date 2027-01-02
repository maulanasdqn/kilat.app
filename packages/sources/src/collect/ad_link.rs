use chrono::{DateTime, Utc};
use kilat_core::domain::entity::ScrapeJobRequest;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::source_search::{GOOGLE_SOURCE, META_SOURCE};
use reqwest::Url;
use serde_json::Value;

use super::page_value::{is_web_url, read_script_value, read_text};
use super::{build_page_request, google_ads, meta_ads, SourcePlan};

const GOOGLE_SCRIPT: &str = include_str!("scripts/google_ad.js");
const GOOGLE_HOST: &str = "adstransparency.google.com";
const META_HOST: &str = "facebook.com";
const META_PATH: &str = "/ads/library";
const GOOGLE_SETTLE_MS: u32 = 1_500;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdLink {
    Meta(String),
    Google { brand: String, ad: String },
}

impl AdLink {
    pub const fn get_source(&self) -> &'static str {
        match self {
            Self::Meta(_) => META_SOURCE,
            Self::Google { .. } => GOOGLE_SOURCE,
        }
    }
}

fn is_code(text: &str, start: &str) -> bool {
    let digits = text.strip_prefix(start).unwrap_or_default();
    !digits.is_empty() && digits.len() < 40 && digits.chars().all(|sign| sign.is_ascii_digit())
}

fn find_meta_link(url: &Url) -> Option<AdLink> {
    let host = url.host_str()?;
    let is_meta = host == META_HOST || host.ends_with(&format!(".{META_HOST}"));
    if !is_meta || !url.path().starts_with(META_PATH) {
        return None;
    }
    let (_, id) = url.query_pairs().find(|(name, _)| name == "id")?;
    is_code(&id, "").then(|| AdLink::Meta(id.into_owned()))
}

fn find_google_link(url: &Url) -> Option<AdLink> {
    if url.host_str()? != GOOGLE_HOST {
        return None;
    }
    let parts: Vec<&str> = url.path().split('/').collect();
    let ["", "advertiser", brand, "creative", ad, ..] = parts[..] else {
        return None;
    };
    (is_code(brand, "AR") && is_code(ad, "CR")).then(|| AdLink::Google {
        brand: brand.to_string(),
        ad: ad.to_string(),
    })
}

pub fn find_ad_link(text: &str) -> Option<AdLink> {
    let text = text.trim();
    let url = if text.contains("://") {
        Url::parse(text)
    } else {
        Url::parse(&format!("https://{text}"))
    };
    let url = url.ok()?;
    find_meta_link(&url).or_else(|| find_google_link(&url))
}

fn read_time(item: &Value, pointer: &str) -> Option<DateTime<Utc>> {
    let seconds = read_text(item, pointer)?.parse().ok()?;
    DateTime::from_timestamp(seconds, 0)
}

impl AdLink {
    pub fn get_url(&self) -> String {
        match self {
            Self::Meta(id) => meta_ads::build_ad_url(id),
            Self::Google { brand, ad } => google_ads::build_ad_url(brand, ad),
        }
    }

    pub fn build_request(&self) -> ScrapeJobRequest {
        let script = match self {
            Self::Meta(_) => meta_ads::build_script(false),
            Self::Google { .. } => GOOGLE_SCRIPT.to_string(),
        };
        let page = build_page_request(SourcePlan {
            url: self.get_url(),
            script: Some(script),
            wait_for_api: None,
        });
        match self {
            Self::Meta(_) => page,
            Self::Google { .. } => ScrapeJobRequest {
                wait_ms: GOOGLE_SETTLE_MS,
                ..page
            },
        }
    }

    fn read_google_ad(&self, extracted: &Value) -> Option<AdDraft> {
        let item = read_script_value(extracted).ok()?;
        let Self::Google { ad, .. } = self else {
            return None;
        };
        if read_text(&item, "/id")? != *ad {
            return None;
        }
        let brand = read_text(&item, "/brand");
        let name = brand.as_deref().unwrap_or("An ad");
        Some(AdDraft {
            title: google_ads::build_title(name),
            image_url: read_text(&item, "/image_url").filter(|url| is_web_url(url)),
            started_at: read_time(&item, "/started"),
            last_shown_at: read_time(&item, "/last_shown"),
            brand,
            ..AdDraft::build_empty(google_ads::SOURCE, &self.get_url())
        })
    }

    pub fn read_ad(&self, extracted: &Value) -> Option<AdDraft> {
        match self {
            Self::Meta(_) => {
                let url = self.get_url();
                let ads = meta_ads::read_ads(extracted).ok()?;
                ads.into_iter().find(|ad| ad.source_url == url)
            }
            Self::Google { .. } => self.read_google_ad(extracted),
        }
    }
}
