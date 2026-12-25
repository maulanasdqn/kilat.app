use serde_json::json;

use super::*;

fn build_row(key: &str, url: Option<&str>) -> PostPicture {
    PostPicture {
        image_key: key.to_string(),
        image_url: url.map(String::from),
    }
}

fn build_post(key: Option<&str>, url: Option<&str>) -> Post {
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "House Blend", "price": null, "currency": "",
            "image_url": url, "image_key": key },
        "words": { "first_line": "Fresh beans", "text": "", "last_line": "" },
        "claims": [], "changes_left": 10, "sentence_count": 6,
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

#[test]
fn list_new_picture_first() {
    let choice = PictureChoice {
        own: vec![build_row("images/a", None), build_row("images/b", None)],
        shop: Vec::new(),
    };
    let added = ["images/new".to_string(), "images/b".to_string()];
    let tiles = list_own_tiles(&choice, &added);
    let keys: Vec<&str> = tiles.iter().map(|row| row.image_key.as_str()).collect();
    assert_eq!(keys, ["images/new", "images/b", "images/a"]);
}

#[test]
fn find_picture_of_post() {
    let link = Some("https://cdn.example/house.jpg");
    let choice = PictureChoice {
        own: Vec::new(),
        shop: vec![build_row("images/house", link)],
    };
    let find = |key, url| find_current(&build_post(key, url), &choice);
    assert_eq!(
        find(Some("images/own"), link).as_deref(),
        Some("images/own")
    );
    assert_eq!(find(None, link).as_deref(), Some("images/house"));
    assert_eq!(find(None, None), None);
}
