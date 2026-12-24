use std::collections::HashSet;

pub fn extract_links(html: &str, start_url: &str, max_depth: u32) -> Vec<String> {
    if max_depth == 0 || html.is_empty() {
        return Vec::new();
    }

    let base_url = extract_base_url(start_url);

    let mut seen = HashSet::new();
    seen.insert(start_url.to_string());

    let base_lower = base_url.to_lowercase();

    for cap in find_href_values(html) {
        let Some(cleaned) = build_absolute_url(cap.trim(), &base_url) else {
            continue;
        };
        if cleaned.to_lowercase().starts_with(&base_lower) && !is_asset(&cleaned) {
            seen.insert(cleaned);
        }
    }

    seen.remove(start_url);
    let without_slash = start_url.trim_end_matches('/');
    seen.remove(without_slash);

    seen.into_iter().collect()
}

pub fn extract_base_url(url: &str) -> String {
    let after_scheme: Vec<&str> = url.split("://").collect();
    if after_scheme.len() < 2 {
        return url.to_string();
    }
    let scheme = after_scheme[0];
    let rest = after_scheme[1];
    let host = rest.split('/').next().unwrap_or(rest);
    format!("{scheme}://{host}")
}

fn find_href_values(html: &str) -> Vec<&str> {
    let mut results = Vec::new();
    let search = "href=\"";
    let mut pos = 0;
    while let Some(start) = html[pos..].find(search) {
        let href_start = pos + start + search.len();
        if let Some(end) = html[href_start..].find('"') {
            results.push(&html[href_start..href_start + end]);
            pos = href_start + end + 1;
        } else {
            break;
        }
    }
    pos = 0;
    let search2 = "href='";
    while let Some(start) = html[pos..].find(search2) {
        let href_start = pos + start + search2.len();
        if let Some(end) = html[href_start..].find('\'') {
            results.push(&html[href_start..href_start + end]);
            pos = href_start + end + 1;
        } else {
            break;
        }
    }
    results
}

fn is_asset(url: &str) -> bool {
    let lower = url.to_lowercase();
    let exts = [
        ".jpg", ".jpeg", ".png", ".gif", ".svg", ".webp", ".ico", ".css", ".js", ".pdf", ".zip",
        ".woff", ".woff2", ".ttf", ".otf", ".mp4", ".mp3", ".avi", ".xml",
    ];
    exts.iter().any(|ext| lower.ends_with(ext))
}

#[cfg(test)]
#[path = "link_extract_tests.rs"]
mod tests;

const SKIPPED_PREFIXES: [&str; 4] = ["#", "javascript:", "mailto:", "tel:"];

fn build_absolute_url(href: &str, base_url: &str) -> Option<String> {
    if href.is_empty()
        || SKIPPED_PREFIXES
            .iter()
            .any(|prefix| href.starts_with(prefix))
    {
        return None;
    }
    let absolute = if href.starts_with("http://") || href.starts_with("https://") {
        href.to_string()
    } else if href.starts_with("//") {
        format!("https:{href}")
    } else if href.starts_with('/') {
        format!("{base_url}{href}")
    } else {
        format!("{base_url}/{href}")
    };
    let without_fragment = absolute.split('#').next().unwrap_or(&absolute);
    Some(without_fragment.trim_end_matches('/').to_string())
}
