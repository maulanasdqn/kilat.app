use crate::domain::entity::ScrapeJobResult;

const MIN_VALID_HTML_LEN: usize = 1024;

pub struct ValidationResult {
    pub is_valid: bool,
    pub reason: Option<String>,
}

pub fn validate(result: &ScrapeJobResult) -> ValidationResult {
    if result.http_status >= 400 {
        return build_invalid(format!("HTTP {}", result.http_status));
    }

    if result.html_length < MIN_VALID_HTML_LEN {
        return build_invalid("page too small (<1KB), likely empty or error".into());
    }

    if let Some(ref html) = result.html {
        if let Some(reason) = detect_block(html) {
            return build_invalid(reason);
        }
    }

    ValidationResult {
        is_valid: true,
        reason: None,
    }
}

fn build_invalid(reason: String) -> ValidationResult {
    ValidationResult {
        is_valid: false,
        reason: Some(reason),
    }
}

fn detect_block(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();

    if lower.contains("cf-browser-verification") || lower.contains("cf-challenge-running") {
        return Some("cloudflare browser verification".into());
    }
    if has_title_text(&lower, "just a moment") || has_title_text(&lower, "attention required") {
        return Some("cloudflare challenge page".into());
    }
    if lower.contains("px-captcha") {
        return Some("perimeterx captcha".into());
    }
    if lower.contains("hcaptcha") || lower.contains("h-captcha") {
        return Some("hcaptcha challenge".into());
    }
    if lower.contains("g-recaptcha") || lower.contains("recaptcha") {
        let has_trigger = lower.contains("challenge") || lower.contains("verify");
        if has_trigger {
            return Some("recaptcha challenge".into());
        }
    }
    if has_title_text(&lower, "access denied") || has_title_text(&lower, "403 forbidden") {
        return Some("access denied".into());
    }
    if lower.contains("captcha") && (lower.contains("challenge") || lower.contains("verify")) {
        return Some("captcha detected".into());
    }

    None
}

fn has_title_text(html: &str, needle: &str) -> bool {
    let Some(start) = html.find("<title") else {
        return false;
    };
    let Some(tag_end) = html[start..].find('>') else {
        return false;
    };
    let content_start = start + tag_end + 1;
    let end = html[content_start..]
        .find("</title")
        .map_or(html.len(), |i| content_start + i);
    html[content_start..end].contains(needle)
}

#[cfg(test)]
#[path = "content_validator_tests.rs"]
mod tests;
