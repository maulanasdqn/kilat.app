use super::error::DomainError;

const MAX_URL_LENGTH: usize = 4096;
const MAX_EMAIL_LENGTH: usize = 320;
const MAX_WEBHOOK_URL_LENGTH: usize = 2048;

pub fn validate_scrape_url(url: &str) -> Result<(), DomainError> {
    if url.is_empty() {
        return Err(DomainError::InvalidInput("url is required".into()));
    }

    if url.len() > MAX_URL_LENGTH {
        return Err(DomainError::InvalidInput(format!(
            "url exceeds maximum length of {MAX_URL_LENGTH}"
        )));
    }

    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(DomainError::InvalidInput(
            "url must use http or https scheme".into(),
        ));
    }

    let host = extract_host(url).ok_or_else(|| DomainError::InvalidInput("invalid url".into()))?;

    if is_private_host(&host) {
        return Err(DomainError::InvalidInput(
            "scraping private/internal addresses is not allowed".into(),
        ));
    }

    Ok(())
}

pub fn validate_email(email: &str) -> Result<(), DomainError> {
    if email.is_empty() {
        return Err(DomainError::InvalidInput(
            "Write your email address.".into(),
        ));
    }
    if email.len() > MAX_EMAIL_LENGTH {
        return Err(DomainError::InvalidInput(
            "This email address is too long. Write a shorter one.".into(),
        ));
    }
    if !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
        return Err(DomainError::InvalidInput(
            "Write a full email address, such as name@example.com.".into(),
        ));
    }
    if email.contains(' ') || email.contains('\n') || email.contains('\r') {
        return Err(DomainError::InvalidInput(
            "An email address has no spaces. Remove them and try again.".into(),
        ));
    }
    Ok(())
}

pub fn validate_webhook_url(url: &str) -> Result<(), DomainError> {
    if url.is_empty() {
        return Ok(());
    }
    if url.len() > MAX_WEBHOOK_URL_LENGTH {
        return Err(DomainError::InvalidInput("webhook url too long".into()));
    }
    if !url.starts_with("https://") {
        return Err(DomainError::InvalidInput(
            "webhook url must use https".into(),
        ));
    }
    let host =
        extract_host(url).ok_or_else(|| DomainError::InvalidInput("invalid webhook url".into()))?;
    if is_private_host(&host) {
        return Err(DomainError::InvalidInput(
            "webhook to private/internal addresses is not allowed".into(),
        ));
    }
    Ok(())
}

fn extract_host(url: &str) -> Option<String> {
    let after_scheme = url.split("://").nth(1)?;
    let host_port = after_scheme.split('/').next()?;
    let host = host_port.split(':').next()?;
    if host.is_empty() {
        return None;
    }
    Some(host.to_lowercase())
}

fn is_private_host(host: &str) -> bool {
    if host == "localhost" || host == "[::1]" {
        return true;
    }

    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        return ip.is_loopback()
            || ip.is_private()
            || ip.is_link_local()
            || ip.is_broadcast()
            || ip.is_unspecified()
            || is_cgnat(ip);
    }

    is_internal_tld(host)
}

fn is_internal_tld(host: &str) -> bool {
    const INTERNAL_SUFFIXES: &[&str] = &[".local", ".internal", ".localhost"];
    INTERNAL_SUFFIXES
        .iter()
        .any(|s| host.len() >= s.len() && host[host.len() - s.len()..].eq_ignore_ascii_case(s))
}

fn is_cgnat(ip: std::net::Ipv4Addr) -> bool {
    let octets = ip.octets();
    octets[0] == 100 && (64..=127).contains(&octets[1])
}

#[cfg(test)]
#[path = "validation_tests.rs"]
mod tests;
