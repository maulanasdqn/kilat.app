use super::*;

fn build_answer(count: usize) -> SavedVersions {
    let bookmark = serde_json::json!({ "id": "b", "folder_id": "f", "kind": "ad",
        "target_id": "a", "title": "Harbor", "image_url": null, "created_at": "" });
    serde_json::from_value(serde_json::json!({
        "folder": { "id": "f", "name": "My ideas" },
        "bookmarks": vec![bookmark; count],
        "saved_before": 0,
    }))
    .expect("The test answer did not parse. Check the SavedVersions fields.")
}

#[test]
fn format_many_saved_versions() {
    let text = format_saved_versions(&build_answer(3));
    assert_eq!(text, "Saved 3 versions to My ideas");
}

#[test]
fn format_one_saved_version() {
    let text = format_saved_versions(&build_answer(1));
    assert_eq!(text, "Saved 1 version to My ideas");
}

#[test]
fn format_no_new_versions() {
    let text = format_saved_versions(&build_answer(0));
    assert_eq!(
        text,
        "All versions are in your boards. The last board is My ideas."
    );
}
