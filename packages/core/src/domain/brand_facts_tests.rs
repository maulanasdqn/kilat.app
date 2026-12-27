use chrono::Duration;

use super::*;
use crate::domain::post_batch::BatchRow;

fn build_list(rows: &[&str]) -> Vec<String> {
    rows.iter().map(ToString::to_string).collect()
}

fn build_facts(others: &[&str]) -> BrandFacts {
    BrandFacts {
        way_to_buy: "Message us on Instagram".into(),
        price: "Knife sharpening from $8".into(),
        others: build_list(others),
        ..BrandFacts::default()
    }
}

fn build_post_facts(others: &[&str]) -> PostFacts {
    PostFacts {
        facts_of_the_brand: build_list(others),
        way_to_buy: Some("Message us on Instagram".into()),
        ..PostFacts::default()
    }
}

#[test]
fn build_facts_without_copies() {
    let rows = [
        "Ready in two days.",
        " ready in  two days ",
        "",
        "We come to you",
    ];
    let facts = build_facts(&rows).build_clean();
    assert_eq!(facts.others, ["Ready in two days", "We come to you"]);
    let long = build_facts(&[&"word ".repeat(60)]).build_clean();
    assert!(long.others[0].chars().count() <= LONGEST_FACT);
}

#[test]
fn reject_too_many_facts() {
    let many: Vec<String> = (0..11).map(|number| format!("Fact {number}")).collect();
    let mut facts = BrandFacts {
        others: many,
        ..BrandFacts::default()
    };
    assert!(facts.validate().is_err());
    facts.others.pop();
    assert!(facts.validate().is_ok());
}

#[test]
fn show_facts_of_site() {
    let site = "We sharpen knives and scissors. Most tools are ready in two days. Since 2009.";
    let facts = build_list(&[
        "We sharpen knives and scissors",
        "Most tools are ready in 3 days",
        "We are the best in town",
        "Write to team@example.com",
        "Free coffee for each visitor",
    ]);
    assert_eq!(
        list_shown_facts(&facts, site),
        ["We sharpen knives and scissors"]
    );
}

#[test]
fn restore_facts_of_brand() {
    let old = BrandDetails {
        website: Some("mill-lane.example".into()),
        facts: build_facts(&["We come to you"]),
        left_out: vec!["cheap".into()],
        ..BrandDetails::default()
    };
    let new = BrandDetails {
        website: old.website.clone(),
        facts: BrandFacts {
            others: vec!["A removed fact".into()],
            ..BrandFacts::default()
        },
        ..BrandDetails::default()
    };
    let same = new.clone().build_with_old(&old);
    assert_eq!((&same.facts, &same.left_out), (&old.facts, &old.left_out));
    let other = BrandDetails {
        website: Some("other.example".into()),
        ..new.clone()
    };
    assert_eq!(other.clone().build_with_old(&old).facts, new.facts);
    let told = BrandDetails {
        website: None,
        ..old.clone()
    };
    let filled = other.build_with_old(&told).facts;
    assert_eq!(filled.way_to_buy, "Message us on Instagram");
    assert_eq!(filled.others, ["A removed fact"]);
}

#[test]
fn rotate_facts_by_turn() {
    let build = |place, has_way| {
        let facts = build_post_facts(&["One", "Two", "Three"]);
        facts.build_turn(FactTurn { place, has_way }, LeftOut::build(&[], "English"))
    };
    let first = |place| build(place, true).facts_of_the_brand[0].clone();
    assert_eq!(
        [first(0), first(1), first(2), first(3)],
        ["One", "Two", "Three", "One"]
    );
    assert_eq!(
        build(0, true).way_to_buy.as_deref(),
        Some("Message us on Instagram")
    );
    assert_eq!(build(1, false).way_to_buy, None);
}

#[test]
fn hide_facts_with_words() {
    let left_out = build_list(&["cheap", "instagram"]);
    let facts = build_post_facts(&["It is cheap", "We come to you"]);
    let turn = FactTurn {
        place: 0,
        has_way: true,
    };
    let facts = facts.build_turn(turn, LeftOut::build(&left_out, "English"));
    assert_eq!(facts.facts_of_the_brand, ["We come to you"]);
    assert_eq!(facts.way_to_buy, None);
}

#[test]
fn count_turn_of_post() {
    let post = Post::build_test();
    let times: Vec<_> = (0..3)
        .map(|days| post.created_at - Duration::days(days))
        .collect();
    let turn = FactTurn::build(&post, &times, None);
    assert_eq!(
        turn,
        FactTurn {
            place: 2,
            has_way: true
        }
    );
    let row = |post_id| BatchRow {
        post_id,
        ..BatchRow::default()
    };
    let batch = PostBatch {
        workspace_id: Uuid::new_v4(),
        person_id: None,
        rows: vec![row(None), row(Some(post.id))],
        is_open: true,
        moved_at: Utc::now(),
        seen_at: None,
        weekly: None,
    };
    assert!(!FactTurn::build(&post, &times, Some(&batch)).has_way);
}

#[test]
fn build_text_with_facts() {
    let text = build_post_facts(&["Knife sharpening from $8"]).build_shop_text();
    assert!(text.contains("from $8") && text.contains("Message us on Instagram"));
    assert!(!has_open_fact("Knife sharpening from $8", &text));
}
