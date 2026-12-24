use super::*;

#[test]
fn accept_valid_urls() {
    assert!(validate_scrape_url("https://example.com").is_ok());
    assert!(validate_scrape_url("http://example.com/path?q=1").is_ok());
    assert!(validate_scrape_url("https://sub.domain.co.uk/page").is_ok());
}

#[test]
fn reject_empty_url() {
    let err = validate_scrape_url("").unwrap_err();
    assert!(matches!(err, DomainError::InvalidInput(_)));
}

#[test]
fn reject_other_url_scheme() {
    assert!(validate_scrape_url("ftp://example.com").is_err());
    assert!(validate_scrape_url("file:///etc/passwd").is_err());
    assert!(validate_scrape_url("javascript:alert(1)").is_err());
}

#[test]
fn reject_localhost() {
    assert!(validate_scrape_url("http://localhost/admin").is_err());
    assert!(validate_scrape_url("http://localhost:3000").is_err());
}

#[test]
fn reject_private_ip() {
    assert!(validate_scrape_url("http://127.0.0.1").is_err());
    assert!(validate_scrape_url("http://10.0.0.1").is_err());
    assert!(validate_scrape_url("http://192.168.1.1").is_err());
    assert!(validate_scrape_url("http://172.16.0.1").is_err());
}

#[test]
fn reject_cgnat_range() {
    assert!(validate_scrape_url("http://100.64.0.1").is_err());
    assert!(validate_scrape_url("http://100.127.255.255").is_err());
}

#[test]
fn reject_link_local() {
    assert!(validate_scrape_url("http://169.254.1.1").is_err());
}

#[test]
fn reject_internal_tlds() {
    assert!(validate_scrape_url("http://service.local").is_err());
    assert!(validate_scrape_url("http://api.internal").is_err());
    assert!(validate_scrape_url("http://test.localhost").is_err());
}

#[test]
fn accept_public_ips() {
    assert!(validate_scrape_url("http://8.8.8.8").is_ok());
    assert!(validate_scrape_url("http://1.1.1.1").is_ok());
}

#[test]
fn reject_long_url() {
    let long = format!("https://example.com/{}", "a".repeat(5000));
    assert!(validate_scrape_url(&long).is_err());
}

#[test]
fn accept_valid_email() {
    assert!(validate_email("user@example.com").is_ok());
}

#[test]
fn reject_invalid_emails() {
    assert!(validate_email("").is_err());
    assert!(validate_email("noatsign").is_err());
    assert!(validate_email("@leading").is_err());
    assert!(validate_email("trailing@").is_err());
    assert!(validate_email("has space@x.com").is_err());
}

#[test]
fn reject_http_webhook() {
    assert!(validate_webhook_url("https://hooks.example.com/cb").is_ok());
    assert!(validate_webhook_url("http://hooks.example.com/cb").is_err());
    assert!(validate_webhook_url("").is_ok());
}

#[test]
fn reject_webhook_ssrf() {
    assert!(validate_webhook_url("https://localhost/cb").is_err());
    assert!(validate_webhook_url("https://127.0.0.1/cb").is_err());
    assert!(validate_webhook_url("https://10.0.0.1/cb").is_err());
    assert!(validate_webhook_url("https://169.254.169.254/metadata").is_err());
}
