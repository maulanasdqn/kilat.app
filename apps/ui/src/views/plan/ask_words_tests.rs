use super::build_ask_message;
use super::format_ask_line;
use super::format_asked_line;
use super::format_stay_line;
use crate::api::ask_types::AskSide;
use crate::api::ask_types::AskView;
use crate::api::post_types::CreditLine;
use crate::api::post_types::PostRequest;

#[test]
fn format_line_with_owner() {
    let line = |left| CreditLine {
        article: 148,
        carousel: 74,
        post: 74,
        left,
        can_pay: false,
        stop: None,
    };
    assert_eq!(
        format_ask_line(&line(40), Some("ted@example.com")),
        "It needs 74 credits, and 40 are left. The owner is ted@example.com"
    );
    assert_eq!(
        format_ask_line(&line(1), None),
        "It needs 74 credits, and 1 is left"
    );
}

#[test]
fn format_who_asked() {
    let view = AskView {
        asked_by: Some(AskSide::You),
        emailed_at: Some("2020-05-04T09:12:00Z".to_string()),
        ..AskView::default()
    };
    let line = format_asked_line(&view).unwrap_or_default();
    assert!(line.starts_with("You asked the owner "), "{line}");
    let team = AskView {
        asked_by: Some(AskSide::Team),
        ..view.clone()
    };
    let line = format_asked_line(&team).unwrap_or_default();
    assert!(line.starts_with("The owner got an email"), "{line}");
    let new = AskView {
        asked_by: None,
        ..view
    };
    assert_eq!(format_asked_line(&new), None);
}

#[test]
fn hide_promise_without_email() {
    let view = AskView::default();
    assert_eq!(format_stay_line(&view, true), Some("Your idea stays here"));
    assert_eq!(format_stay_line(&view, false), None);
}

#[test]
fn write_message_with_idea() {
    let request = PostRequest {
        idea: Some(" Fresh beans ".to_string()),
        ..PostRequest::default()
    };
    let link = "https://kilat.test/plans";
    assert_eq!(
        build_ask_message(Some(&request), link),
        "I want to write this post in kilat: \"Fresh beans\". We need a plan for it. See the \
         plans: https://kilat.test/plans"
    );
    assert!(build_ask_message(None, link).starts_with("I want to write posts in kilat."));
}
