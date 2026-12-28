use kilat_core::domain::company_contact::ContactPage;
use kilat_sources::collect::{build_contact_request, read_contact};
use serde_json::json;

#[test]
fn read_contact_rows() {
    let extracted = json!({ "script": {
        "host": "www.northbeam.example",
        "addresses": [
            { "address": "Hello@Northbeam.example", "page": "contact", "url": "https://northbeam.example/pages/contact" },
            { "address": "mara@northbeam.example", "page": "legal", "url": "https://northbeam.example/legal" },
            { "address": "bad@northbeam.example", "page": "home", "url": "javascript:alert(1)" },
            { "page": "home" }
        ],
        "texts": ["14 Harbor Street, Portland, OR 97201", 7]
    }});
    let site = read_contact(&extracted).expect("The contact did not parse.");
    let rows: Vec<_> = site
        .addresses
        .iter()
        .map(|row| (row.address.as_str(), row.page))
        .collect();
    assert_eq!(
        rows,
        [
            ("hello@northbeam.example", ContactPage::Contact),
            ("mara@northbeam.example", ContactPage::Other)
        ]
    );
    assert_eq!(site.host.as_deref(), Some("www.northbeam.example"));
    assert_eq!(site.texts, ["14 Harbor Street, Portland, OR 97201"]);
}

#[test]
fn build_public_contact_request() {
    let request = build_contact_request("Northbeam.example")
        .expect("The test found no request. Check the test setup.");
    assert_eq!(request.url, "https://northbeam.example/");
    assert!(build_contact_request("192.168.0.4").is_err());
}
