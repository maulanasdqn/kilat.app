use super::*;

fn build_look(state: LookState, videos: i64) -> OwnLook {
    OwnLook {
        text: "Is decaf good?".to_string(),
        state,
        videos,
        questions: 0,
    }
}

#[test]
fn show_free_look() {
    let (title, detail) = build_look(LookState::Empty, 6).format_empty(Some(12));
    assert_eq!(
        title,
        "We found no question about \u{201c}Is decaf good?\u{201d}"
    );
    assert_eq!(detail, "We read 6 videos. You pay no credits for this");
    let detail = build_look(LookState::Empty, 0).format_empty(None).1;
    assert_eq!(detail, "YouTube has no open comments about it");
    let (title, detail) = build_look(LookState::Failed, 0).format_empty(Some(12));
    assert_eq!(title, "YouTube did not answer");
    assert_eq!(
        detail,
        "Ask it again in one hour. You pay no credits for this"
    );
}

#[test]
fn show_look_price() {
    assert_eq!(
        format_look_action(Some(12)),
        "Look for it on YouTube, 12 credits"
    );
    assert_eq!(format_look_action(None), "Look for it on YouTube");
    assert!(format_look_price(Some(1)).contains("for 1 credit."));
}

#[test]
fn find_look_by_search() {
    let list = QuestionList {
        topics: Vec::new(),
        is_looking: false,
        last_seen_at: None,
        wider: Vec::new(),
        own: vec![build_look(LookState::Found, 6)],
        look_credits: None,
        items: Vec::new(),
    };
    assert!(list.find_own(" is  DECAF good? ").is_some());
    assert!(list.find_own("decaf").is_none());
}
