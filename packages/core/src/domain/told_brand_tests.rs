use super::*;

fn build_told(offer: &str, language: Option<&str>) -> BrandDetails {
    let told = ToldBrand {
        name: "Northbeam".into(),
        offer: offer.into(),
        way_to_buy: "Call or text".into(),
        language: language.map(str::to_string),
    };
    told.build_details()
}

#[test]
fn read_type_from_sentence() {
    let details = build_told("Coffee beans for people at home", Some("en-US"));
    assert_eq!(details.product_types, ["Coffee beans"]);
    assert_eq!(details.website, None);
    assert_eq!(details.buyers, "People at home");
    assert_eq!(details.language.as_deref(), Some("en"));
    assert_eq!(details.facts.way_to_buy, "Call or text");
}

#[test]
fn hide_buyers_without_people() {
    assert_eq!(build_told("Knife sharpening for $8", None).buyers, "");
    assert_eq!(build_told("Knife sharpening", None).buyers, "");
    assert_eq!(build_told("Knives", Some("xx")).language, None);
}

#[test]
fn find_country_of_zone() {
    assert_eq!(find_zone_country("Europe/Berlin"), Some("DE"));
    assert_eq!(find_zone_country("America/Los_Angeles"), Some("US"));
    assert_eq!(find_zone_country("Asia/Tokyo"), None);
}
