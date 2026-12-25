use super::*;

const ANSWER: &str = r##"{
    "brands": [{
        "id": "fa8b41f1", "name": "Tally Jar", "color": "#1f6f54", "is_open": true,
        "waiting": 0, "planned": 2, "next_time": null
    }],
    "removed": [{ "id": "1", "name": null, "color": null, "last_day": "January 24" }],
    "can_remove": true,
    "last_day": "January 24",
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
    assert_eq!(page.removed[0].last_day, "January 24");
    assert_eq!(page.find_removable_open().as_deref(), Some("fa8b41f1"));
    assert!(page.has_list());
    let closed = OwnBrands {
        removed: Vec::new(),
        can_remove: false,
        ..page.clone()
    };
    assert_eq!(closed.find_removable_open(), None);
    assert!(!closed.has_list());
    assert_eq!(page.brands[0].name.as_deref(), Some("Tally Jar"));
    let offer = page.offer.expect("The offer was not read.");
    assert_eq!((offer.plan, offer.brands), (PlanKind::Pro, 4));
}
