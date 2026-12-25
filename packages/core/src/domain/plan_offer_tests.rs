use super::*;

fn build_prices() -> PriceList {
    let build = |plan, cents, credits| PlanOffer {
        plan,
        cents,
        credits,
        shops: 5,
        channels: 5,
        people: 3,
        brands: 1,
    };
    PriceList {
        currency: "usd".to_string(),
        offers: vec![
            build(PlanKind::Starter, 4_900, 2_000),
            build(PlanKind::Pro, 9_900, 5_000),
        ],
    }
}

#[test]
fn find_enough_plan() {
    let prices = build_prices();
    assert_eq!(prices.find_advice(444, 14), Some(PlanKind::Starter));
    assert_eq!(prices.find_advice(1_036, 14), Some(PlanKind::Pro));
    assert_eq!(prices.find_advice(500, 1), Some(PlanKind::Pro));
    assert_eq!(prices.find_advice(0, 0), Some(PlanKind::Starter));
}

#[test]
fn compare_two_plans() {
    let prices = build_prices();
    assert!(prices.is_bigger(PlanKind::Pro, PlanKind::Starter));
    assert!(!prices.is_bigger(PlanKind::Starter, PlanKind::Pro));
    assert!(!prices.is_bigger(PlanKind::Pro, PlanKind::Pro));
}
