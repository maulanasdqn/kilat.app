use super::*;

#[test]
fn valid_urls() {
    assert!(validate_scrape_url("https://example.com").is_ok());
    assert!(validate_scrape_url("http://example.com/path?q=1").is_ok());
    assert!(validate_scrape_url("https://sub.domain.co.uk/page").is_ok());
}

#[test]
fn empty_url_rejected() {
    let err = validate_scrape_url("").unwrap_err();
    assert!(matches!(err, DomainError::InvalidInput(_)));
}

#[test]
fn non_http_scheme_rejected() {
    assert!(validate_scrape_url("ftp://example.com").is_err());
    assert!(validate_scrape_url("file:///etc/passwd").is_err());
    assert!(validate_scrape_url("javascript:alert(1)").is_err());
}

#[test]
fn localhost_rejected() {
    assert!(validate_scrape_url("http://localhost/admin").is_err());
    assert!(validate_scrape_url("http://localhost:3000").is_err());
}

#[test]
fn private_ip_rejected() {
    assert!(validate_scrape_url("http://127.0.0.1").is_err());
    assert!(validate_scrape_url("http://10.0.0.1").is_err());
    assert!(validate_scrape_url("http://192.168.1.1").is_err());
    assert!(validate_scrape_url("http://172.16.0.1").is_err());
}

#[test]
fn cgnat_rejected() {
    assert!(validate_scrape_url("http://100.64.0.1").is_err());
    assert!(validate_scrape_url("http://100.127.255.255").is_err());
}

#[test]
fn link_local_rejected() {
    assert!(validate_scrape_url("http://169.254.1.1").is_err());
}

#[test]
fn internal_tlds_rejected() {
    assert!(validate_scrape_url("http://service.local").is_err());
    assert!(validate_scrape_url("http://api.internal").is_err());
    assert!(validate_scrape_url("http://test.localhost").is_err());
}

#[test]
fn public_ips_allowed() {
    assert!(validate_scrape_url("http://8.8.8.8").is_ok());
    assert!(validate_scrape_url("http://1.1.1.1").is_ok());
}

#[test]
fn url_length_limit() {
    let long = format!("https://example.com/{}", "a".repeat(5000));
    assert!(validate_scrape_url(&long).is_err());
}

#[test]
fn valid_email() {
    assert!(validate_email("user@example.com").is_ok());
}

#[test]
fn invalid_emails() {
    assert!(validate_email("").is_err());
    assert!(validate_email("noatsign").is_err());
    assert!(validate_email("@leading").is_err());
    assert!(validate_email("trailing@").is_err());
    assert!(validate_email("has space@x.com").is_err());
}

#[test]
fn webhook_must_be_https() {
    assert!(validate_webhook_url("https://hooks.example.com/cb").is_ok());
    assert!(validate_webhook_url("http://hooks.example.com/cb").is_err());
    assert!(validate_webhook_url("").is_ok());
}

#[test]
fn webhook_ssrf_blocked() {
    assert!(validate_webhook_url("https://localhost/cb").is_err());
    assert!(validate_webhook_url("https://127.0.0.1/cb").is_err());
    assert!(validate_webhook_url("https://10.0.0.1/cb").is_err());
    assert!(validate_webhook_url("https://169.254.169.254/metadata").is_err());
}
