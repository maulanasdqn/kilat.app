use super::{AskLetter, AskReason, OfferLine};
use crate::domain::credit::PlanKind;
use crate::domain::plan_offer::PlanOffer;

const LETTER: AskLetter = AskLetter {
    site_url: "https://kilat.test/",
    brand: "Harbor Roast",
    idea: Some("Our new decaf is here on Friday"),
    product: Some("Decaf, 340 g, $19.00"),
};
const PEOPLE: (&str, &str) = ("owner@example.com", "editor@example.com");
const STARTER: PlanOffer = PlanOffer {
    plan: PlanKind::Starter,
    cents: 4_900,
    credits: 2_000,
    shops: 5,
    channels: 5,
    people: 3,
    brands: 1,
};

#[test]
fn write_idea_and_price() {
    let offer = OfferLine {
        offer: &STARTER,
        currency: "usd",
        post_credits: 74,
    };
    let reason = AskReason::Credits(PlanKind::Trial);
    let mail = LETTER.build_ask_mail(PEOPLE, (reason, Some(&offer)));
    assert_eq!(mail.to, "owner@example.com");
    assert_eq!(
        mail.subject,
        "Your team wants to write a post for Harbor Roast"
    );
    assert_eq!(
        mail.text,
        "A new post waits for your plan\n\neditor@example.com works on this idea in your \
         workspace. The trial has too few credits left to write it\n\n“Our new decaf is here on \
         Friday”\nDecaf, 340 g, $19.00\n\nStarter costs $49 a month. You get 2,000 credits each \
         month, about 27 posts. Cancel when you want\n\nSee the plans:\n\
         https://kilat.test/settings/credits/empty\n\nIf you do nothing, you pay nothing. The \
         idea stays in kilat\n"
    );
    assert_eq!(mail.stop_link, None);
}

#[test]
fn write_without_idea() {
    let letter = AskLetter {
        idea: None,
        ..LETTER
    };
    let mail = letter.build_ask_mail(PEOPLE, (AskReason::TrialOver, None));
    assert!(mail.text.starts_with("Your team asks for a plan\n"));
    assert!(mail.text.contains("The free trial ended\n"));
    assert!(!mail.text.contains("340 g"));
    assert!(mail.text.contains("/settings/credits/plans"));
    assert!(mail.text.ends_with("you pay nothing\n"));
}

#[test]
fn format_paid_plan() {
    let reason = AskReason::Credits(PlanKind::Pro);
    let mail = LETTER.build_ask_mail(PEOPLE, (reason, None));
    assert!(mail.text.contains("your plan stays the same"));
    assert!(!mail.text.contains("a month"));
}

#[test]
fn write_open_mail() {
    let mail = LETTER.build_open_mail("editor@example.com");
    assert_eq!(mail.subject, "Harbor Roast: you can write your post now");
    assert!(mail.text.contains("https://kilat.test/create/idea"));
    assert!(mail.text.contains("Our new decaf is here on Friday"));
}
