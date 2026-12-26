use super::*;
use crate::domain::post::{PostProof, PostWords};

fn build_row(large: &str, small: &str) -> CardWords {
    CardWords {
        large: large.to_string(),
        small: small.to_string(),
    }
}

fn build_post() -> Post {
    Post {
        words: PostWords {
            first_line: "Your beans are six months old".to_string(),
            text: "We roast 12 bags on Monday. The best cup starts there.".to_string(),
            last_line: "Look at the date".to_string(),
        },
        ..Post::default()
    }
}

fn build_facts() -> PostFacts {
    let facts = PostFacts {
        brand: "Northbeam".to_string(),
        product: "House Blend 250 g".to_string(),
        price: Some("$14.00".to_string()),
        ..PostFacts::default()
    };
    build_card_facts(&facts, &build_post())
}

fn list_rows() -> Vec<CardWords> {
    vec![
        build_row("Your beans are old", "Swipe"),
        build_row("We roast on Monday", "12 bags a week"),
        build_row("One bag has 250 g", ""),
        build_row("Old beans taste flat", ""),
        build_row("Look at the date", "Then smell it"),
    ]
}

fn accept_rows(rows: &[CardWords], problems: &[SentenceProblem]) -> Option<Vec<CardWords>> {
    build_true_rows(
        rows,
        problems,
        (&build_facts(), &|text| !text.contains('\u{1F389}')),
    )
}

#[test]
fn accept_true_rows() {
    assert_eq!(accept_rows(&list_rows(), &[]), Some(list_rows()));
}

#[test]
fn remove_open_words() {
    let mut rows = list_rows();
    rows[1].small = "Ready in 4 days".to_string();
    rows[2].large = "Now $14.00".to_string();
    let good = accept_rows(&rows, &[]).expect("The rows are not good.");
    assert_eq!(good.len(), 4);
    assert_eq!(good[1], build_row("We roast on Monday", ""));
    let mut rows = list_rows();
    rows[0].large = "Save 30 percent".to_string();
    assert_eq!(accept_rows(&rows, &[]), None);
    let mut rows = list_rows();
    rows[3].large = "a".repeat(MAX_LARGE + 1);
    rows[2].large = "Party \u{1F389}".to_string();
    assert_eq!(accept_rows(&rows, &[]), None);
}

#[test]
fn use_true_sentences() {
    let problem = |number: usize, text: &str| SentenceProblem {
        number,
        true_sentence: text.to_string(),
    };
    let problems = [problem(1, "Your beans have a date"), problem(4, "")];
    let good = accept_rows(&list_rows(), &problems).expect("The rows are not good.");
    assert_eq!(good[0].large, "Your beans have a date");
    assert_eq!(good[1].small, "");
}

#[test]
fn remove_late_rows() {
    let mut rows = list_rows();
    rows.extend(list_rows());
    rows.push(build_row("The last step", ""));
    let rows = build_short_rows(rows);
    assert_eq!(rows.len(), MAX_CARDS);
    assert_eq!(rows[5].large, "The last step");
}

#[test]
fn find_new_claims() {
    let build = |large: &str| Card {
        large: large.to_string(),
        small: String::new(),
        color: String::new(),
        image_key: None,
    };
    let (post, facts) = (build_post(), build_facts());
    let find = |cards: &[Card], old: &[Card], post: &Post| {
        let claim = find_card_claim((cards, old), post, &facts);
        claim.map(|claim| claim.sentence)
    };
    let open = [build("Fresh beans"), build("Ready in 4 days")];
    let sentence = find(&open, &[], &post);
    assert_eq!(sentence.as_deref(), Some("Ready in 4 days"));
    assert_eq!(find(&open, &open, &post), None);
    assert_eq!(
        find(&[build("The best cup starts there.")], &[], &post),
        None
    );
    let proven = Post {
        proofs: vec![PostProof {
            sentence: "Ready in 4 days".to_string(),
            link: None,
        }],
        ..post
    };
    assert_eq!(find(&open, &[], &proven), None);
}
