const LONGEST_SHOP: usize = 80;
const SOCIAL_HOSTS: [&str; 5] = [
    "instagram.com",
    "facebook.com",
    "fb.com",
    "tiktok.com",
    "youtube.com",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShopAddress {
    Empty,
    Website(String),
    Social,
    Unknown,
}

fn is_social(host: &str) -> bool {
    SOCIAL_HOSTS.iter().any(|name| {
        let front = host.strip_suffix(name);
        front.is_some_and(|front| front.is_empty() || front.ends_with('.'))
    })
}

fn is_host(host: &str) -> bool {
    let is_letter = |letter: char| letter.is_alphanumeric() || letter == '-' || letter == '.';
    let has_end = host
        .rsplit_once('.')
        .is_some_and(|(name, end)| !name.is_empty() && end.len() > 1);
    has_end && host.len() <= LONGEST_SHOP && host.chars().all(is_letter)
}

pub fn read_shop_address(address: &str) -> ShopAddress {
    let address = address.trim().to_lowercase();
    if address.is_empty() {
        return ShopAddress::Empty;
    }
    let rest = address
        .split_once("://")
        .map_or(&*address, |(_, rest)| rest);
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.trim_start_matches("www.");
    if !is_host(host) {
        return ShopAddress::Unknown;
    }
    if is_social(host) {
        return ShopAddress::Social;
    }
    ShopAddress::Website(host.to_string())
}

#[cfg(test)]
#[path = "shop_address_tests.rs"]
mod tests;
