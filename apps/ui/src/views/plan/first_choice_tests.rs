use super::*;

fn build_offers(current: Option<&str>) -> PlanOffers {
    let build = |plan: &str, cents: i64, brands: i64| {
        serde_json::json!({
            "plan": plan, "cents": cents, "credits": 2000, "shops": 5, "channels": 5,
            "people": 3, "brands": brands, "posts": 27,
        })
    };
    serde_json::from_value(serde_json::json!({
        "currency": "usd", "offers": [build("starter", 4900, 1), build("pro", 9900, 4)],
        "posts_made": 6, "days": 14, "advice": "starter", "free_until": null,
        "current": current, "is_ending": false, "is_late": false,
    }))
    .expect("The offers are not valid.")
}

#[test]
fn find_larger_plan_first() {
    let find = |current, brands| find_first_choice(&build_offers(current), (false, brands));
    assert_eq!(find(Some("starter"), 1), PlanKind::Pro);
    assert_eq!(find(Some("pro"), 1), PlanKind::Pro);
    assert_eq!(find(None, 1), PlanKind::Starter);
    assert_eq!(find(None, 3), PlanKind::Pro);
}

#[test]
fn find_plan_that_ends() {
    let mut offers = build_offers(Some("starter"));
    offers.is_ending = true;
    assert_eq!(find_first_choice(&offers, (false, 1)), PlanKind::Starter);
    assert_eq!(find_first_choice(&offers, (true, 1)), PlanKind::Pro);
}
