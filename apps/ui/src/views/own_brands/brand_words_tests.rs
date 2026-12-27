use serde_json::json;
use serde_json::Value;

use super::*;
use crate::api::own_brand_types::BrandWait;
use crate::api::plan_types::PlanTime;

fn build_brand() -> OwnBrand {
    OwnBrand {
        id: "1".to_string(),
        name: Some("Tally Jar".to_string()),
        color: None,
        is_open: false,
        is_in_setup: false,
        waiting: 0,
        planned: 0,
        next_time: None,
        wait: None,
    }
}

#[test]
fn show_brand_line() {
    let brand = build_brand();
    assert_eq!(format_brand_line(&brand), "No post is planned");
    let time = PlanTime {
        date: "2027-01-08".to_string(),
        day: "Friday".to_string(),
        time: "09:00".to_string(),
        zone_name: "New York".to_string(),
    };
    let planned = OwnBrand {
        next_time: Some(time),
        ..brand.clone()
    };
    let line = format_brand_line(&planned);
    assert_eq!(line, "Next post on Friday at 09:00");
    let waiting = |waiting| OwnBrand {
        waiting,
        ..planned.clone()
    };
    assert_eq!(format_brand_line(&waiting(2)), "2 posts need you");
    assert_eq!(format_brand_line(&waiting(1)), "1 post needs you");
    assert!(is_waiting(&waiting(1)));
    let stopped = |has_started| OwnBrand {
        wait: Some(BrandWait {
            day: "January 24".to_string(),
            has_started,
        }),
        ..waiting(1)
    };
    assert_eq!(format_brand_line(&stopped(false)), "Open until January 24");
    let line = "Waits. You can still read its posts";
    assert_eq!(format_brand_line(&stopped(true)), line);
    assert!(!is_waiting(&stopped(true)));
}

#[test]
fn format_early_brand() {
    let brand = OwnBrand {
        is_in_setup: true,
        ..build_brand()
    };
    assert_eq!(format_brand_line(&brand), "Go on with the setup");
}

#[test]
fn format_note_of_wait() {
    let limit = BrandLimit {
        plan: PlanKind::Starter,
        brands: 1,
    };
    let end = "You can read and download these posts, but no post goes out";
    let line = format!("Starter has 1 brand. {end}");
    assert_eq!(format_wait_note(Some(limit)), line);
    let line = format!("Your plan has fewer brands. {end}");
    assert_eq!(format_wait_note(None), line);
}

#[test]
fn show_open_brand() {
    let brand = build_brand();
    let open = OwnBrand {
        is_open: true,
        waiting: 3,
        ..brand.clone()
    };
    assert_eq!(format_brand_line(&open), "Open now");
    assert!(!is_waiting(&open));
    let new = OwnBrand {
        name: None,
        ..brand
    };
    assert_eq!(format_brand_line(&new), "Go on with the setup");
    assert_eq!(format_brand_name(None), "New brand");
}

#[test]
fn show_price_of_brands() {
    let offer = BrandOffer {
        currency: "usd".to_string(),
        plan: PlanKind::Pro,
        cents: 9_900,
        credits: 5_000,
        brands: 4,
    };
    assert_eq!(format_offer_title(&offer), "Pro has 4 brands");
    let price = format_offer_price(&offer);
    assert_eq!(price, "$99 a month. All brands share 5,000 credits");
    let shared = format_shared_credits(3_240);
    assert_eq!(shared, "All brands share your 3,240 credits");
}

#[test]
fn show_lost_plans() {
    assert_eq!(format_lost_plans(0), None);
    let lines = [1, 2].map(|count| format_lost_plans(count).unwrap_or_default());
    assert_eq!(
        lines,
        [
            "1 planned post will not go out",
            "2 planned posts will not go out"
        ]
    );
    assert_eq!(format_removed_name(Some("Tally Jar")), "Tally Jar");
    assert_eq!(format_removed_name(None), "this brand");
}

#[test]
fn list_credits_of_accounts() {
    let brand = |id: &str, name: &str| {
        json!({ "id": id, "name": name, "color": null, "is_open": false, "waiting": 0,
            "planned": 0, "next_time": null })
    };
    let mut page = json!({
        "brands": [brand("1", "Harbor"), brand("2", "Northbeam"), brand("3", "Glow")],
        "removed": [], "can_remove": false, "last_day": "January 24", "credits_left": 74,
        "can_add": false, "offer": null,
        "shared_credits": [{ "brand_ids": ["1", "3"], "credits_left": 74 }],
    });
    let list_texts = |page: &Value| {
        let page: OwnBrands = serde_json::from_value(page.clone()).expect("The page was not read.");
        let lines = list_credit_lines(&page).into_iter();
        lines
            .map(|line| (line.text, line.has_plans_link))
            .collect::<Vec<_>>()
    };
    let build = |rows: &[(&str, bool)]| {
        let rows = rows.iter();
        rows.map(|(text, has_link)| ((*text).to_string(), *has_link))
            .collect::<Vec<_>>()
    };
    let shared = build(&[("All brands share your 74 credits", false)]);
    assert_eq!(list_texts(&page), shared);
    page["shared_credits"][0]["ended_plan"] = json!("pro");
    page["brands"][0]["is_open"] = json!(true);
    assert_eq!(list_texts(&page), build(&[("Your plan ended", true)]));
    page["shared_credits"] = json!([
        { "brand_ids": ["1", "3"], "credits_left": 74 },
        { "brand_ids": ["2"], "credits_left": 4_926, "ended_plan": "trial" },
    ]);
    let lines = [
        ("Harbor, Glow: 74 credits", false),
        ("Northbeam: the trial ended", false),
    ];
    assert_eq!(list_texts(&page), build(&lines));
}
