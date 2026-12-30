use super::build_link_preview;
use crate::api::early::EarlyAnswers;

const SITE: &str = "https://kilat.app";

fn build_answers(path: &str, body: &str) -> EarlyAnswers {
    EarlyAnswers {
        rows: vec![(path.to_string(), body.to_string())],
    }
}

fn build_item(id: &str, image_key: Option<&str>) -> serde_json::Value {
    serde_json::json!({
        "id": id, "title": "Hook", "image_url": null, "image_key": image_key,
        "ad": null, "note": null, "is_liked": false
    })
}

#[test]
fn build_board_preview() {
    let board = serde_json::json!({
        "name": "Hooks that work", "brand_name": "Northbeam Coffee",
        "items": [build_item("a", None), build_item("b", Some("boards/b.jpg"))]
    });
    let answers = build_answers("/shared/abc", &board.to_string());
    let preview = build_link_preview(&answers, SITE);
    assert_eq!(
        preview.title,
        "Hooks that work, a board from Northbeam Coffee"
    );
    assert_eq!(preview.image, "https://kilat.app/api/v1/media/boards/b.jpg");
    assert!(!preview.is_general);
}

#[test]
fn build_general_preview() {
    let preview = build_link_preview(&EarlyAnswers::default(), SITE);
    assert_eq!(preview.title, "See the ads that last");
    assert!(preview.is_general);
    let other = build_answers("/account", "{}");
    assert!(build_link_preview(&other, SITE).is_general);
}

#[test]
fn build_preview_without_pictures() {
    let board = serde_json::json!({ "name": "Ideas", "brand_name": " ", "items": [] });
    let answers = build_answers("/shared/abc", &board.to_string());
    let preview = build_link_preview(&answers, SITE);
    assert_eq!(preview.title, "Ideas, a board on kilat");
    assert!(preview.image.starts_with("https://kilat.app/"));
}
