use super::*;

fn build_offers(free_until: Option<&str>) -> PlanOffers {
    let build = |plan, cents, posts| PlanOffer {
        plan,
        cents,
        credits: 2_000,
        shops: 5,
        channels: 5,
        people: 3,
        brands: 1,
        posts,
    };
    PlanOffers {
        currency: "usd".to_string(),
        offers: vec![
            build(PlanKind::Starter, 4_900, 27),
            build(PlanKind::Pro, 9_900, 67),
        ],
        posts_made: 6,
        days: 14,
        advice: Some(PlanKind::Starter),
        free_until: free_until.map(str::to_string),
        current: None,
        is_ending: false,
        is_late: false,
        last_plan: None,
        asked: None,
        competitors: 0,
    }
}

#[test]
fn format_offer_of_plan() {
    let offers = build_offers(None);
    let line = "About 27 posts a month. 5 competitors, 5 channels and 3 people";
    assert_eq!(format_offer_content(&offers.offers[0], false), line);
    let line = "About 27 posts a month. 5 competitors, 5 channels, 3 people and 1 brand";
    assert_eq!(format_offer_content(&offers.offers[0], true), line);
    let advice = format_advice(&offers, PlanKind::Starter);
    let line = "You made 6 posts in two weeks, so this is enough";
    assert_eq!(advice.as_deref(), Some(line));
    assert_eq!(format_advice(&offers, PlanKind::Pro), None);
    let busy = PlanOffers {
        advice: Some(PlanKind::Pro),
        days: 30,
        ..offers
    };
    let advice = format_advice(&busy, PlanKind::Pro);
    let line = "You made 6 posts in 30 days, so you need this plan";
    assert_eq!(advice.as_deref(), Some(line));
}

#[test]
fn format_advice_of_brands() {
    let mut offers = build_offers(None);
    offers.offers[1].brands = 4;
    let advice = |plan, brands| format_offer_advice(&offers, (plan, brands));
    let line = "You have 3 brands. This plan has 1";
    assert_eq!(advice(PlanKind::Starter, 3).as_deref(), Some(line));
    assert_eq!(advice(PlanKind::Pro, 3), None);
    let line = "You made 6 posts in two weeks, so this is enough";
    assert_eq!(advice(PlanKind::Starter, 1).as_deref(), Some(line));
    assert_eq!(find_roomy_plan(&offers, 1), Some(PlanKind::Starter));
    assert_eq!(find_roomy_plan(&offers, 3), Some(PlanKind::Pro));
    assert_eq!(find_roomy_plan(&offers, 9), Some(PlanKind::Starter));
}

#[test]
fn format_title_of_plans() {
    let mut offers = build_offers(None);
    offers.offers[1].brands = 4;
    assert_eq!(format_plans_title(&offers, true), "Pro has 4 brands");
    assert_eq!(format_plans_title(&offers, false), "Keep your posts coming");
    offers.current = Some(PlanKind::Pro);
    assert_eq!(format_plans_title(&offers, true), "Change your plan");
}

#[test]
fn find_plan_with_brands() {
    let mut offers = build_offers(None);
    assert!(!offers.has_more_brands());
    assert_eq!(find_brand_plan(&offers), None);
    offers.offers[1].brands = 4;
    assert!(offers.has_more_brands());
    assert_eq!(find_brand_plan(&offers), Some(PlanKind::Pro));
    offers.current = Some(PlanKind::Starter);
    assert_eq!(find_brand_plan(&offers), Some(PlanKind::Pro));
    offers.current = Some(PlanKind::Pro);
    assert_eq!(find_brand_plan(&offers), None);
}

#[test]
fn build_bill_in_trial() {
    let offers = build_offers(Some("2027-01-07T12:00:00Z"));
    let bill = build_first_bill(&offers, (&offers.offers[0], false));
    assert_eq!(bill.rows[0], ["You pay today", "$0"]);
    assert!(bill.rows[1][0].starts_with("On January 7"));
    assert_eq!(bill.rows[2], ["Then each month", "$49"]);
    assert_eq!(bill.button, "Continue with Starter, $0 today");
    let today = build_first_bill(&offers, (&offers.offers[0], true));
    assert_eq!(today.rows[0], ["You pay today", "$49"]);
    assert_eq!(today.rows[1], ["New credits today", "2,000"]);
    assert_eq!(today.button, "Start Starter, $49 today");
    let late = build_offers(None);
    let bill = build_first_bill(&late, (&late.offers[1], false));
    assert_eq!(bill.rows[0], ["You pay today", "$99"]);
    assert_eq!(bill.rows.len(), 3);
}

#[test]
fn build_bill_of_move() {
    let mut offers = build_offers(None);
    offers.current = Some(PlanKind::Starter);
    let mut wanted = PlanMove {
        plan: PlanKind::Pro,
        cents_today: 7_642,
        at: "2027-01-10T12:00:00Z".to_string(),
        next_bill_at: "2027-02-10T12:00:00Z".to_string(),
        is_now: true,
    };
    let bill = build_move_bill(&offers, &wanted);
    assert_eq!(bill.button, "Move to Pro, $76.42 today");
    assert_eq!(bill.rows[0], ["You pay today", "$76.42"]);
    assert_eq!(bill.rows[1][0], "New credits today");
    assert_eq!(bill.rows[2][1], "$99");
    wanted.plan = PlanKind::Starter;
    let bill = build_move_bill(&offers, &wanted);
    assert_eq!(bill.button, "Go on with Starter, $76.42 today");
}

#[test]
fn show_end_of_last_plan() {
    let mut offers = build_offers(None);
    let line = "Your trial ended. The plan starts today";
    assert_eq!(format_offer_line(&offers), line);
    offers.last_plan = Some(PlanKind::Pro);
    let line = "Your plan ended. The new plan starts today";
    assert_eq!(format_offer_line(&offers), line);
}

#[test]
fn count_new_credits() {
    let offers = build_offers(None);
    let credits = offers.offers[0].credits;
    assert_eq!(find_new_credits(&offers, PlanKind::Starter), Some(credits));
    let current = PlanOffers {
        current: Some(PlanKind::Starter),
        ..offers
    };
    assert_eq!(find_new_credits(&current, PlanKind::Starter), None);
}
