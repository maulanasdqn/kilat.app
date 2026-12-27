use serde::{Deserialize, Serialize};

const NETWORKS: [(&str, &str); 10] = [
    ("instagram.com", "Instagram"),
    ("facebook.com", "Facebook"),
    ("tiktok.com", "TikTok"),
    ("youtube.com", "YouTube"),
    ("pinterest.com", "Pinterest"),
    ("x.com", "X"),
    ("twitter.com", "X"),
    ("linkedin.com", "LinkedIn"),
    ("threads.net", "Threads"),
    ("snapchat.com", "Snapchat"),
];
const SHARE_PARTS: [&str; 5] = ["sharer", "/share", "intent/", "pin/create", "dialog/"];
const WEB_STARTS: [&str; 2] = ["https://", "http://"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SocialLink {
    pub network: String,
    pub url: String,
}

fn find_host(url: &str) -> Option<String> {
    let rest = WEB_STARTS
        .iter()
        .find_map(|start| url.strip_prefix(start))?;
    let host = rest.split(['/', '?', '#']).next()?;
    Some(host.to_lowercase())
}

fn find_network(url: &str) -> Option<&'static str> {
    let host = find_host(url)?;
    let is_match = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    let found = NETWORKS.iter().find(|(domain, _)| is_match(domain));
    found.map(|(_, network)| *network)
}

fn is_share_link(url: &str) -> bool {
    let url = url.to_lowercase();
    SHARE_PARTS.iter().any(|part| url.contains(part))
}

pub fn list_social_links(urls: &[String]) -> Vec<SocialLink> {
    let mut links: Vec<SocialLink> = Vec::new();
    for url in urls.iter().filter(|url| !is_share_link(url)) {
        let Some(network) = find_network(url) else {
            continue;
        };
        if links.iter().all(|link| link.network != network) {
            links.push(SocialLink {
                network: network.to_string(),
                url: url.clone(),
            });
        }
    }
    links
}

#[cfg(test)]
#[path = "site_socials_tests.rs"]
mod tests;
