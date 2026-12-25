use serde_json::{json, Value};

use super::*;
use crate::domain::post::MAX_LINE;

const PLANNED_AT: &str = "2026-12-28T10:00:00Z";
const LATER: &str = "2026-12-30T10:00:00Z";

fn build_draft(kind: &str, text: &str, more: &Value) -> Value {
    let mut draft = json!({
        "id": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0009", "kind": kind, "title": "Fresh beans",
        "text": text, "created_at": "2026-12-01T10:00:00Z",
    });
    for (name, value) in more.as_object().expect("The fields are not an object.") {
        draft[name] = value.clone();
    }
    draft
}

fn build_planned(channel: &str, at: &str) -> Value {
    json!({ "channel": channel, "is_out": false, "at": at, "planned_by": "aB3xK9" })
}

fn move_draft(draft: &Value, files: &MovedFiles) -> Vec<Post> {
    let old = json!({
        "id": "0f2c5a34-5d5a-4a3e-9f0e-0d9b8b1c0001", "time_zone": "Europe/Berlin",
        "created_at": "2026-11-02T08:00:00Z",
        "people": [{"id": "aB3xK9", "email": "mara@example.com", "password_hash": null,
            "is_confirmed": true, "is_closed": false, "has_second_step": false,
            "created_at": "2026-11-02T08:00:00Z"}],
        "waiting": {}, "drafts": [draft],
    });
    let old = serde_json::from_value(old).expect("The old workspace did not load.");
    build_moved_posts(&old, files)
}

fn move_text(kind: &str, text: &str) -> Post {
    let mut posts = move_draft(&build_draft(kind, text, &json!({})), &MovedFiles::new());
    posts.remove(0)
}

#[test]
fn split_first_line() {
    let words = move_text("linkedin", "Fresh beans\n\nWe roast.\n\nOrder now").words;
    assert_eq!(words.first_line, "Fresh beans");
    assert_eq!(words.text, "We roast.\n\nOrder now");
    let long = "a".repeat(MAX_LINE + 1);
    let post = move_text("threads", &long);
    assert_eq!(
        (post.words.first_line.as_str(), &post.words.text),
        ("", &long)
    );
    assert_eq!(post.get_title(), "Fresh beans");
}

#[test]
fn split_thread_of_x() {
    let post = move_text("x", "One\n---\nTwo\n\n---\n");
    assert!(post.is_fixed());
    assert_eq!(post.words.build_text(), "One\n\nTwo");
    let work = post.moved.expect("The post did not move.");
    let parts: Vec<&str> = work.parts.iter().map(|part| part.text.as_str()).collect();
    assert_eq!(parts, ["One", "Two"]);
    assert!(!move_text("x", "One").is_fixed());
}

#[test]
fn move_words_of_blog() {
    let text = "b".repeat(MAX_TEXT * 2);
    let post = move_text("blog", &text);
    assert!(post.is_fixed());
    assert_eq!(post.words.text, text);
}

#[test]
fn move_slides_and_files() {
    let slides = json!([{ "title": "One", "body": "We roast." }]);
    let more = json!({ "slides": slides, "files": ["a.png", "lost.png"] });
    let picture = WorkFile {
        key: "images/a".to_string(),
        name: "picture.png".to_string(),
    };
    let files = MovedFiles::from([("a.png".to_string(), picture)]);
    let post = move_draft(&build_draft("carousel", "Our week", &more), &files).remove(0);
    assert_eq!(post.words.first_line, "Fresh beans");
    assert_eq!(post.words.text, "Our week");
    assert_eq!(post.product.image_key.as_deref(), Some("images/a"));
    assert_eq!(post.moved.map(|work| work.files.len()), Some(1));
}

#[test]
fn use_title_of_script() {
    let script = "# Old beans go stale\n6 weeks | Most bags are six weeks old.\nMonday | We roast.";
    let draft = build_draft("short_video", script, &json!({ "is_ai_made": true }));
    let post = move_draft(&draft, &MovedFiles::new()).remove(0);
    assert_eq!(
        post.words.build_text(),
        "Old beans go stale\n\nMade with AI"
    );
    let work = post.moved.expect("The post did not move.");
    assert!(work.is_fixed);
    assert_eq!(work.parts[0].title, "6 weeks");
    assert_eq!(work.parts[1].text, "We roast.");
    let plain = move_text("long_video", "Monday | We roast.");
    assert_eq!(plain.words.build_text(), "Fresh beans");
}

#[test]
fn use_first_slide() {
    let slides = json!([{ "title": "One", "body": "We roast." }, { "title": "", "body": "Two" }]);
    let draft = build_draft("carousel", "", &json!({ "slides": slides }));
    let post = move_draft(&draft, &MovedFiles::new()).remove(0);
    assert_eq!(post.words.build_text(), "Fresh beans\n\nWe roast.");
    assert_eq!(post.moved.map(|work| work.parts.len()), Some(2));
}

#[test]
fn copy_post_for_times() {
    let posts = json!([
        build_planned("facebook", PLANNED_AT),
        build_planned("instagram", LATER),
        build_planned("instagram", PLANNED_AT),
    ]);
    let draft = build_draft("carousel", "Our week", &json!({ "posts": posts }));
    let moved = move_draft(&draft, &MovedFiles::new());
    let plans: Vec<PostPlan> = moved.iter().filter_map(|post| post.plan.clone()).collect();
    assert_eq!(plans[0].places, [PostPlace::Facebook, PostPlace::Instagram]);
    assert_eq!(plans[1].places, [PostPlace::Instagram]);
    assert_eq!(plans[0].planned_by, Some(build_person_id("aB3xK9")));
    let copy = moved[1].moved.as_ref().expect("The copy did not move.");
    assert_eq!(copy.copy_of, Some(moved[0].id));
    let again = move_draft(&draft, &MovedFiles::new());
    assert_eq!(again, moved);
}

#[test]
fn move_date_of_blog() {
    let posts =
        json!([{ "channel": "wordpress", "is_out": true, "at": PLANNED_AT, "planned_by": null }]);
    let draft = build_draft("blog", "Our week", &json!({ "posts": posts }));
    let post = move_draft(&draft, &MovedFiles::new()).remove(0);
    assert!(post.posted.is_empty());
    let used_at = post.used_at.map(|at| at.to_rfc3339());
    assert_eq!(used_at.as_deref(), Some("2026-12-28T10:00:00+00:00"));
}
