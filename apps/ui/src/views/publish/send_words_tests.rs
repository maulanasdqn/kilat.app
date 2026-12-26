use serde_json::json;
use serde_json::Value;

use super::*;

fn build_post(kind: &str, files: &[&str], parts: &Value) -> Post {
    let files: Vec<Value> = files.iter().map(|name| json!({ "name": name })).collect();
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "Our week", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": "", "text": "One", "last_line": "" },
        "claims": [], "changes_left": 0, "sentence_count": 1,
        "moved": { "kind": kind, "parts": parts, "files": files, "is_fixed": true },
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

#[test]
fn count_pictures_in_help() {
    let none = json!([]);
    let help = |kind: &str, files: &[&str]| {
        format_send_help(
            &build_post(kind, files, &none),
            (false, PostPlace::Facebook),
        )
    };
    assert!(help("carousel", &["a.png", "b.png"]).ends_with("opens the 2 pictures"));
    assert!(help("facebook", &["a.png"]).ends_with("opens the picture"));
    assert!(help("facebook", &[]).ends_with("copies your words"));
    assert!(help("short_video", &["a.png", "clip.mp4"]).ends_with("opens the video"));
    let parts = json!([{ "title": "", "text": "One" }]);
    assert_eq!(
        format_send_help(&build_post("x", &[], &parts), (false, PostPlace::X)),
        THREAD_HELP
    );
}
