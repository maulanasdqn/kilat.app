use super::super::post_mail::tests::build_letter;
use super::*;
use crate::domain::due_card::tests::{build_moment, build_test_card, build_test_project};

fn build_given(title: &str) -> GivenCard {
    let project = build_test_project(ProjectTemplate::Sales);
    let mut card = build_test_card(&project, (title, 3));
    card.fields.value = Some(480_000);
    card.fields.day = "2026-12-30".parse().ok();
    GivenCard {
        project,
        card,
        from: Some("mia@northbeam.example".to_string()),
    }
}

fn build_mail(cards: &[GivenCard]) -> Mail {
    let mail = build_letter("").build_given_mail(cards, (Tz::UTC, build_moment()));
    mail.expect("There is no email.")
}

#[test]
fn write_given_card() {
    let given = build_given("Pine Coworking");
    let mail = build_mail(std::slice::from_ref(&given));
    assert_eq!(mail.subject, "Pine Coworking is yours now");
    let wanted = format!(
        "Pine Coworking is yours now\n\nmia@northbeam.example gave you this company in Sales\n\n\
         Pine Coworking\nNegotiate, $4,800. Follow up on December 30\n\n\
         Open the card:\nhttps://kilat.test/projects/{}?card=7\n\n{WORK_END}",
        given.project.id
    );
    assert!(mail.text.starts_with(&wanted), "{}", mail.text);
}

#[test]
fn join_given_cards() {
    let titles = ["Pine Coworking", "Fern Hotel", "Harbor View Inn"];
    let mail = build_mail(&titles.map(build_given));
    assert_eq!(mail.subject, "Pine Coworking and 2 more are yours now");
    assert!(mail
        .text
        .starts_with("3 cards are yours now\n\nPine Coworking\n"));
    assert!(mail.text.contains("Harbor View Inn\nmia@northbeam.example"));
    let many = vec![build_given("Fern Hotel"); 12];
    assert!(build_mail(&many).text.contains("And 2 more cards"));
}
