use chrono_tz::Tz;

use super::super::post_mail::tests::build_letter;
use super::*;
use crate::domain::credit::PlanKind;
use crate::domain::plan_offer::PlanOffer;

fn build_mail(posts: usize, pictures: &[&str]) -> Mail {
    let offer = PlanOffer {
        plan: PlanKind::Starter,
        cents: 4_900,
        credits: 2_000,
        shops: 5,
        channels: 5,
        people: 3,
        brands: 1,
    };
    let letter = build_letter("Northbeam Coffee");
    let trial = TrialLetter {
        letter: &letter,
        zone: Tz::UTC,
        posts,
        offer: &offer,
        currency: "usd",
        post_credits: 74,
    };
    trial.build_end_mail(pictures.iter().map(ToString::to_string).collect())
}

#[test]
fn write_end_with_posts() {
    let mail = build_mail(3, &["https://kilat.test/a", "https://kilat.test/b"]);
    assert_eq!(
        mail.subject,
        "Northbeam Coffee: your 3 posts are still here"
    );
    let text = "Your trial ended. Your 3 posts are still here\n\n\
        You pay nothing. You can read and download your posts at any time\n\n\
        See my 3 posts:\nhttps://kilat.test/create/posts\n\n\
        Do you want to write more?\nStarter costs $49 a month, for about 27 posts\n\
        See the plans:\nhttps://kilat.test/settings/credits/plans\n\n\
        This is the last email about your trial\n\n\
        Choose your emails:\nhttps://kilat.test/settings?part=emails\n";
    assert_eq!(mail.text, text);
    assert!(mail.stop_link.is_some());
    let html = mail.html.unwrap_or_default();
    assert_eq!(html.matches("<img").count(), 2);
    assert_eq!(html.matches("width=\"33%\"").count(), 3);
}

#[test]
fn write_end_one_post() {
    let mail = build_mail(1, &[]);
    assert_eq!(mail.subject, "Northbeam Coffee: your post is still here");
    assert!(mail.text.contains("See my post:"), "{}", mail.text);
    assert!(!mail.html.unwrap_or_default().contains("<img"));
}
