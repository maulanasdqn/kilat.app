use super::*;
use crate::api::brand_types::Country;

fn build_draft(name: &str, offer: &str, types: &[&str]) -> BrandDetails {
    BrandDetails {
        name: name.into(),
        offer: offer.into(),
        product_types: types.iter().map(|name| (*name).to_string()).collect(),
        ..BrandDetails::default()
    }
}

#[test]
fn find_first_missing_field() {
    let missing = |name, offer, types| find_missing_field(&build_draft(name, offer, types));
    assert_eq!(missing(" ", "Beans", &["Coffee"]), Some(BrandField::Name));
    assert_eq!(missing("Pine", "", &["Coffee"]), Some(BrandField::Offer));
    assert_eq!(missing("Pine", "Beans", &[]), Some(BrandField::Types));
    assert_eq!(missing("Pine", "Beans", &["Coffee"]), None);
}

#[test]
fn find_missing_search_words() {
    let service = BrandDetails {
        is_service: true,
        ..build_draft("Tally Jar", "A budget app", &[])
    };
    assert_eq!(find_missing_field(&service), Some(BrandField::Words));
}

#[test]
fn select_choices_under_limit() {
    let mut chosen = vec!["Coffee".to_string()];
    set_choice(&mut chosen, "Tea", 2);
    set_choice(&mut chosen, "Honey", 2);
    assert_eq!(chosen, ["Coffee", "Tea"]);
    set_choice(&mut chosen, "coffee", 2);
    assert_eq!(chosen, ["Tea"]);
}

#[test]
fn sort_chosen_types_first() {
    let known = ["Coffee".to_string(), "Tea".to_string()];
    let choices = list_type_choices(&["Tea".to_string(), "Honey".to_string()], &known);
    assert_eq!(choices, ["Tea", "Honey", "Coffee"]);
}

#[test]
fn format_reason_of_ad() {
    let sells = FitReason::Sells("Coffee beans".into());
    assert_eq!(format_reason(&sells), "Also sells coffee beans");
    let service = FitReason::About("Budget app".into());
    assert_eq!(format_reason(&service), "About budget app");
    let follows = FitReason::Follows("Harbor Roast".into());
    assert_eq!(format_reason(&follows), "You follow Harbor Roast");
}

#[test]
fn format_few_fitting_ads() {
    assert_eq!(format_ideas_title(0), "We found no ad that fits yet");
    assert_eq!(format_ideas_title(1), "We found only 1 ad");
    assert_eq!(format_ideas_title(3), "Three ads you can learn from");
}

#[test]
fn format_tone_and_language() {
    assert_eq!(
        format_voice("Friendly", Some("English")),
        "Friendly, in English"
    );
    assert_eq!(format_voice(" ", Some("German")), "German");
    assert_eq!(format_voice("", None), "");
}

#[test]
fn format_rival_row() {
    let rival = RivalBrand {
        brand: "Mill Lane".into(),
        product_type: "Coffee beans".into(),
        ad_count: 1,
    };
    assert_eq!(
        format_rival_detail(&rival, false),
        "Sells coffee beans, 1 ad"
    );
    assert_eq!(format_rival_detail(&rival, true), "1 ad about coffee beans");
    assert_eq!(format_rivals_action(1), "Follow this brand");
    assert_eq!(format_rivals_action(2), "Follow these 2 brands");
}

#[test]
fn format_topic_of_search() {
    let search = BrandSearch {
        product_type: "Coffee beans".into(),
        country: Country {
            code: "US".into(),
            name: "United States".into(),
        },
        is_running: true,
    };
    assert_eq!(
        format_search_topic(&search),
        "coffee beans in the United States"
    );
}

fn build_plan(plan: &str) -> PlanView {
    serde_json::from_value(serde_json::json!({
        "plan": plan, "ends_at": "2026-12-31T00:00:00Z", "is_over": false, "granted": 500,
        "credits_left": 500, "posts_left": 6, "work": [], "post_credits": 74,
    }))
    .expect("The plan is not valid.")
}

#[test]
fn format_first_price() {
    let start = "Tap an ad that lasts. We write your own version";
    assert_eq!(format_first_detail(None), start);
    let trial = format_first_detail(Some(&build_plan("trial")));
    assert_eq!(trial, format!("{start}, with 74 of your 500 free credits"));
    let paid = format_first_detail(Some(&build_plan("starter")));
    assert_eq!(paid, format!("{start}, with 74 credits"));
}
