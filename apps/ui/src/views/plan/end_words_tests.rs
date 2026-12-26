use super::*;
use crate::api::credit_types::PlanKind;

fn build_offers(current: PlanKind) -> PlanOffers {
    let build = |plan, cents, posts, room| PlanOffer {
        plan,
        cents,
        credits: 2_000,
        shops: room * 5,
        channels: 5,
        people: 3,
        brands: room,
        posts,
    };
    PlanOffers {
        currency: "usd".to_string(),
        offers: vec![
            build(PlanKind::Starter, 4_900, 27, 1),
            build(PlanKind::Pro, 9_900, 67, 4),
        ],
        posts_made: 20,
        days: 30,
        advice: Some(PlanKind::Starter),
        free_until: None,
        current: Some(current),
        is_ending: false,
        is_late: false,
        last_plan: None,
        asked: None,
        competitors: 3,
    }
}

#[test]
fn show_smaller_plan() {
    let offers = build_offers(PlanKind::Pro);
    let offer = find_smaller_plan(&offers, 1).unwrap();
    let words = build_smaller_offer(&offers, offer);
    assert_eq!(words.title, "Starter costs $49, not $99");
    let line = "You made 20 posts since your last bill. Starter has about 27 posts a month";
    assert_eq!(words.line, line);
    assert_eq!(words.button, "See Starter");
}

#[test]
fn hide_plan_without_room() {
    let offers = build_offers(PlanKind::Pro);
    assert_eq!(find_smaller_plan(&offers, 2), None);
    let many = PlanOffers {
        competitors: 6,
        ..offers.clone()
    };
    assert_eq!(find_smaller_plan(&many, 1), None);
    let busy = PlanOffers {
        advice: Some(PlanKind::Pro),
        ..offers
    };
    assert_eq!(find_smaller_plan(&busy, 1), None);
    assert_eq!(find_smaller_plan(&build_offers(PlanKind::Starter), 1), None);
}

#[test]
fn find_page_for_reason() {
    let open = StayState {
        can_write: true,
        has_help: true,
    };
    let page = |reason, state| find_stay_offer(reason, state).map(|offer| offer.page);
    assert_eq!(page(EndReason::HighPrice, open), None);
    let ideas = Some(Route::WeekIdeas {});
    assert_eq!(page(EndReason::LittleUse, open), ideas);
    assert_eq!(
        page(EndReason::WeakPosts, open),
        Some(Route::OwnBrand {
            from: "/settings/credits/cancel".to_string()
        })
    );
    let from = "/settings/credits/cancel".to_string();
    let help = Some(Route::Help { from });
    assert_eq!(page(EndReason::MissingPart, open), help);
    let closed = StayState {
        can_write: false,
        has_help: false,
    };
    let reasons = REASONS.map(|(reason, _)| page(reason, closed));
    assert_eq!(reasons, [None, None, None, None]);
}
