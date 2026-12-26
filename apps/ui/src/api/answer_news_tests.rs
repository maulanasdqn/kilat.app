use serde_json::json;

use super::*;

const ANA: &str = "ana@example.com";

fn build_found(yes_step: &str, is_missed: bool) -> FoundAnswer {
    serde_json::from_value(json!({
        "asked": { "planner": ANA, "maker": ANA, "is_yours": false, "post": {
            "id": "a1", "product": { "id": null, "title": "House Blend", "price": null, "currency": "", "image_url": null, "image_key": null }, "state": "ready", "problem": null,
            "words": { "first_line": "Fresh beans", "text": "", "last_line": "" }, "claims": [],
            "used_at": null, "changes_left": 1, "sentence_count": 1,
            "plan": { "places": ["instagram"], "yes": { "given": null, "wish": null } },
            "yes_step": yes_step, "is_missed": is_missed, "yes_key": "k1",
        } },
        "person": ANA, "is_own": false,
    }))
    .expect("The answer is correct.")
}

fn find_past(yes_step: &str, is_missed: bool) -> Option<PastStep> {
    let found = build_found(yes_step, is_missed);
    let old = found.asked.post.clone();
    match found.find_news(&old)? {
        AnswerNews::Past(past) => Some(past.step),
        AnswerNews::Words(_) => None,
    }
}

#[test]
fn find_first_answer() {
    assert_eq!(find_past("change", false), Some(PastStep::Changes));
    assert_eq!(find_past("given", false), Some(PastStep::Given));
    assert_eq!(find_past("waits", true), Some(PastStep::Over));
    assert_eq!(find_past("change", true), Some(PastStep::Over));
    assert_eq!(find_past("waits", false), None);
    assert_eq!(find_past("free", false), None);
}

#[test]
fn find_changed_words() {
    let found = build_found("waits", false);
    let mut old = found.asked.post.clone();
    old.yes_key = "k0".to_string();
    let post = Box::new(found.asked.post.clone());
    assert_eq!(found.find_news(&old), Some(AnswerNews::Words(post)));
}

#[test]
fn read_own_answer() {
    let found = build_found("change", false);
    let post = found.asked.post.clone();
    let own = FoundAnswer::build_own(&found.asked, post.clone());
    assert!(own.is_own);
    assert_eq!(own.find_news(&post), None);
}

#[test]
fn save_note_of_reader() {
    let found = build_found("change", false);
    let old = found.asked.post.clone();
    let news = found.find_news(&old).expect("A person was first.");
    let AnswerNews::Past(past) = news.build_with_note(" No price ") else {
        panic!("The answer is past.");
    };
    assert_eq!(past.note.as_deref(), Some("No price"));
    assert_eq!(past.person.as_deref(), Some(ANA));
}
