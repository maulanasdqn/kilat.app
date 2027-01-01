use kilat_sources::collect::{build_site_request, read_site};
use serde_json::json;

#[test]
fn read_site_good_values() {
    let extracted = json!({ "script": {
        "name": null, "title": "Northbeam", "description": " Fresh coffee ", "language": "de",
        "country": "DE", "shipCountries": ["de", "XX", 4, "US"], "logo": "javascript:alert(1)", "colors": ["#7a3b12", "red", "#12"],
        "texts": ["For people who brew at home", 7],
        "pictures": ["https://cdn.example/a.jpg", "data:image/png;base64,aa", 4],
        "products": [{ "title": "Kaffeebohnen", "type": null }, { "title": "  ", "type": "x" }]
    }});
    let site = read_site(&extracted).expect("The site did not parse.");
    assert_eq!(site.description.as_deref(), Some("Fresh coffee"));
    assert_eq!(site.logo_url, None);
    assert_eq!(site.colors, ["#7a3b12"]);
    assert_eq!(site.items.len(), 1);
    assert_eq!(site.ship_countries, ["DE", "US"]);
    assert_eq!(site.texts, ["For people who brew at home"]);
    assert_eq!(site.pictures, ["https://cdn.example/a.jpg"]);
}

#[test]
fn build_public_site_request() {
    let request = build_site_request("https://Northbeam.example/about")
        .expect("The test found no request. Check the test setup.");
    assert_eq!(request.url, "https://northbeam.example/");
    assert!(build_site_request("192.168.0.4").is_err());
    assert!(build_site_request("db.internal").is_err());
}
