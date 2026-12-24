use kilat_sources::collect::{build_site_request, read_site};
use serde_json::json;

#[test]
fn reads_the_site_and_leaves_out_bad_values() {
    let extracted = json!({ "script": {
        "name": null, "title": "Northbeam", "description": " Fresh coffee ", "language": "de",
        "country": "DE", "logo": "javascript:alert(1)", "colors": ["#7a3b12", "red", "#12"],
        "products": [{ "title": "Kaffeebohnen", "type": null }, { "title": "  ", "type": "x" }]
    }});
    let site = read_site(&extracted).expect("The site did not parse.");
    assert_eq!(site.description.as_deref(), Some("Fresh coffee"));
    assert_eq!(site.logo_url, None);
    assert_eq!(site.colors, ["#7a3b12"]);
    assert_eq!(site.items.len(), 1);
}

#[test]
fn opens_the_home_page_of_a_public_site() {
    let request = build_site_request("https://Northbeam.example/about").expect("No request.");
    assert_eq!(request.url, "https://northbeam.example/");
    assert!(build_site_request("192.168.0.4").is_err());
    assert!(build_site_request("db.internal").is_err());
}
