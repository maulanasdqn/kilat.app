use super::*;

#[test]
fn extract_domain_https() {
    assert_eq!(
        DomainThrottle::extract_domain("https://example.com/page"),
        Some("example.com".into())
    );
}

#[test]
fn extract_domain_with_port() {
    assert_eq!(
        DomainThrottle::extract_domain("http://api.example.com:8080/v1"),
        Some("api.example.com".into())
    );
}

#[test]
fn extract_domain_subdomain() {
    assert_eq!(
        DomainThrottle::extract_domain("https://www.sub.example.co.uk/path"),
        Some("www.sub.example.co.uk".into())
    );
}

#[test]
fn extract_domain_none_for_invalid() {
    assert_eq!(DomainThrottle::extract_domain("not-a-url"), None);
}

#[test]
fn extract_domain_lowercase() {
    assert_eq!(
        DomainThrottle::extract_domain("https://EXAMPLE.COM"),
        Some("example.com".into())
    );
}
