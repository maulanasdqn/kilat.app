use reqwest::Url;

const HIDDEN_LABEL: &str = "hidden";

pub fn build_proxy_label(proxy_url: &str) -> String {
    let Ok(mut parsed) = Url::parse(proxy_url) else {
        return HIDDEN_LABEL.to_string();
    };
    if parsed.set_password(None).is_err() {
        return HIDDEN_LABEL.to_string();
    }
    parsed.to_string()
}

#[cfg(test)]
#[path = "proxy_label_tests.rs"]
mod tests;
