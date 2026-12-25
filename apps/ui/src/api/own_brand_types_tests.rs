use super::*;

const ANSWER: &str = r##"{
    "brands": [{
        "id": "fa8b41f1", "name": "Tally Jar", "color": "#1f6f54", "is_open": true,
        "waiting": 0, "next_time": null
    }],
    "credits_left": 230,
    "can_add": false,
    "offer": {
        "currency": "usd", "plan": "pro", "cents": 9900, "credits": 5000, "shops": 20,
        "channels": 8, "people": 10, "brands": 4
    }
}"##;

#[test]
fn read_brands_of_api() {
    let page: OwnBrands = serde_json::from_str(ANSWER).expect("The answer was not read.");
    assert!(page.has_place());
    assert_eq!(page.brands[0].name.as_deref(), Some("Tally Jar"));
    let offer = page.offer.expect("The offer was not read.");
    assert_eq!((offer.plan, offer.brands), (PlanKind::Pro, 4));
}
