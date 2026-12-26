use serde_json::json;

use super::*;

fn build_ad(days_seen: i64, is_stopped: bool) -> Ad {
    serde_json::from_value(json!({
        "id": "a1", "source": "google_ads", "source_url": "https://ads.example/a1",
        "title": "Fresh beans", "brand": "Mill Lane", "started_at": "2026-12-01T00:00:00Z",
        "last_seen_at": "2026-12-13T00:00:00Z", "days_running": 12, "days_since_seen": days_seen,
        "is_stopped": is_stopped, "created_at": "2026-12-01T00:00:00Z",
    }))
    .expect("The test ad did not parse.")
}

fn build_answer(kind: &str, name: Option<&str>, text: Option<&str>) -> BoardAnswer {
    BoardAnswer {
        id: "1".into(),
        bookmark_id: "b1".into(),
        kind: kind.into(),
        name: name.map(str::to_string),
        text: text.map(str::to_string),
    }
}

fn build_folder(count: i64, token: Option<&str>) -> Folder {
    Folder {
        id: "f1".into(),
        name: "Coffee".into(),
        bookmark_count: count,
        share_token: token.map(str::to_string),
    }
}

#[test]
fn format_run_shows_state() {
    assert_eq!(
        format_saved_run(&build_ad(9, true)),
        "Mill Lane, stopped after 12 days. We keep it here for you"
    );
    assert_eq!(
        format_saved_run(&build_ad(0, false)),
        "Mill Lane, running for 12 days"
    );
    assert_eq!(
        format_saved_run(&build_ad(9, false)),
        "Mill Lane, ran for 12 days. Last checked on December 13, 2026"
    );
}

#[test]
fn format_run_without_start() {
    let ad = Ad {
        days_running: None,
        days_since_found: Some(5),
        ..build_ad(0, false)
    };
    assert_eq!(
        format_saved_run(&ad),
        "Mill Lane. We first saw this ad 5 days ago"
    );
}

#[test]
fn format_line_tells_readers() {
    assert_eq!(
        format_board_line(&build_folder(1, None)),
        "1 idea. Only you can see this"
    );
    assert_eq!(
        format_board_line(&build_folder(0, None)),
        "No ideas yet. Only you can see this"
    );
    assert_eq!(
        format_board_line(&build_folder(3, Some("t"))),
        "3 ideas. People with the link can see this"
    );
}

#[test]
fn list_answers_by_kind() {
    let answers = [
        build_answer("like", None, None),
        build_answer("comment", Some("Jo"), Some("Use this")),
        build_answer("comment", None, Some("No")),
    ];
    assert_eq!(
        format_like_line(&answers).as_deref(),
        Some("1 person likes this")
    );
    let comments = list_comments(&answers);
    assert_eq!(comments[0], ("Jo".to_string(), "Use this".to_string()));
    assert_eq!(comments[1], ("Someone".to_string(), "No".to_string()));
    assert_eq!(format_like_line(&answers[1..]), None);
}

#[test]
fn build_link_adds_token() {
    assert_eq!(
        build_share_link("https://kilat.app", "abc"),
        "https://kilat.app/shared/abc"
    );
}

#[test]
fn format_run_of_screenshot() {
    let ad = Ad {
        source: ADDED_SOURCE.into(),
        created_at: "2026-12-26T10:00:00Z".into(),
        days_running: None,
        ..build_ad(0, false)
    };
    let line = format_saved_run(&ad);
    assert!(
        line.ends_with(". You added this on December 26, 2026"),
        "{line}"
    );
    assert_eq!(find_ad_state(&ad), None);
    let line = format_saved_run(&Ad { brand: None, ..ad });
    assert_eq!(line, "You added this on December 26, 2026");
}
