use super::*;

fn build_found(address: &str, page: ContactPage) -> FoundAddress {
    FoundAddress {
        address: address.to_string(),
        page,
        page_url: "https://harborroast.example/pages/contact".to_string(),
    }
}

fn build_site(addresses: &[&str], texts: &[&str]) -> CompanySite {
    CompanySite {
        addresses: addresses
            .iter()
            .map(|address| build_found(address, ContactPage::Contact))
            .collect(),
        texts: texts.iter().map(ToString::to_string).collect(),
        ..CompanySite::default()
    }
}

fn find_address(addresses: &[&str]) -> Option<String> {
    match build_site(addresses, &[]).find_contact("harborroast.example") {
        ContactFind::Found(found) => Some(found.address),
        _ => None,
    }
}

#[test]
fn find_general_address_first() {
    let own = [
        "mara@harborroast.example",
        "support@harborroast.example",
        "hello@harborroast.example",
    ];
    assert_eq!(
        find_address(&own).as_deref(),
        Some("hello@harborroast.example")
    );
    assert_eq!(
        find_address(&["harborroast@gmail.com", "mara@harborroast.example"]).as_deref(),
        Some("mara@harborroast.example")
    );
    assert_eq!(
        find_address(&["mara@harborroast.example", "info@gmail.com"]).as_deref(),
        Some("info@gmail.com")
    );
    assert_eq!(
        find_address(&["harborroast@gmail.com"]).as_deref(),
        Some("harborroast@gmail.com")
    );
}

#[test]
fn hide_wrong_addresses() {
    let wrong = [
        "hello@webagency.example",
        "no-reply@harborroast.example",
        "privacy@harborroast.example",
        "jobs@harborroast.example",
        "hello",
    ];
    assert_eq!(find_address(&wrong), None);
}

#[test]
fn accept_final_host() {
    let site = CompanySite {
        host: Some("www.harborroast.example".to_string()),
        ..build_site(&["hello@harborroast.example"], &[])
    };
    let found = site.find_contact("harbor-roast.myshopify.example");
    assert!(matches!(found, ContactFind::Found(_)));
    let other = build_site(&["hello@harborroast.example"], &[]);
    let found = other.find_contact("harbor-roast.myshopify.example");
    assert_eq!(found, ContactFind::Missing);
}

#[test]
fn read_opt_out_sentences() {
    let closed = [
        "Do not use our email address for advertising.",
        "We do not accept unsolicited emails.",
        "No unsolicited emails to this address, please.",
        "We expressly prohibit the use of these contact details for solicitation.",
        "This site will not give, sell, or otherwise transfer addresses to any other party.",
    ];
    for text in closed {
        let site = build_site(&["hello@harborroast.example"], &[text]);
        let found = site.find_contact("harborroast.example");
        assert_eq!(found, ContactFind::Closed, "{text}");
    }
    let open = [
        "We do not send unsolicited emails.",
        "We will never send unsolicited messages to your email address.",
        "We use advertising cookies.",
        "Email us for a wholesale price.",
    ];
    for text in open {
        let site = build_site(&["hello@harborroast.example"], &[text]);
        let found = site.find_contact("harborroast.example");
        assert!(matches!(found, ContactFind::Found(_)), "{text}");
    }
}

#[test]
fn show_companies_abroad() {
    assert!(is_known_abroad(Some("DE"), "harborroast.example"));
    assert!(is_known_abroad(None, "harborroast.de"));
    assert!(!is_known_abroad(Some("US"), "harborroast.example"));
    assert!(!is_known_abroad(None, "harborroast.example"));
    let site = build_site(&["hello@harborroast.de"], &[]);
    assert_eq!(site.find_contact("harborroast.de"), ContactFind::Abroad);
}

#[test]
fn build_name_from_website() {
    assert_eq!(build_site_name("www.harbor-roast.example"), "Harbor roast");
    assert_eq!(build_site_name("oak.example"), "Oak");
}

#[test]
fn compare_websites() {
    assert!(is_same_site(
        Some("www.harborroast.example"),
        "harborroast.example"
    ));
    assert!(is_same_site(
        Some("harborroast.example"),
        "www.harborroast.example"
    ));
    assert!(!is_same_site(Some("oak.example"), "harborroast.example"));
    assert!(!is_same_site(None, "harborroast.example"));
}
