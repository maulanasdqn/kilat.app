use serde_json::json;
use serde_json::Value;

use super::*;

fn build_post(kind: &str, parts: &Value) -> Post {
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "Our week", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "", "text": "One\n---\nTwo more", "last_line": "" },
        "claims": [], "changes_left": 0, "sentence_count": 2,
        "moved": { "kind": kind, "parts": parts, "files": [{ "name": "clip.mp4" }],
            "is_fixed": true, "copy_of": null },
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

#[test]
fn send_first_part() {
    let parts = json!([{ "title": "", "text": "One" }, { "title": "", "text": "Two more" }]);
    let post = build_post("x", &parts);
    assert!(post.is_fixed() && post.is_thread() && post.can_plan());
    assert_eq!(post.build_sent_text(), "One");
    assert_eq!(post.count_letters(PostPlace::X), 8);
    assert_eq!(post.count_letters(PostPlace::Threads), 16);
    assert!(post.list_work_files()[0].is_clip());
}

#[test]
fn send_all_words() {
    let parts = json!([{ "title": "Day one", "text": "We roast." }]);
    let post = build_post("carousel", &parts);
    assert!(!post.is_thread());
    assert_eq!(post.build_sent_text(), "One\n---\nTwo more");
    assert!(!build_post("blog", &json!([])).can_plan());
}
