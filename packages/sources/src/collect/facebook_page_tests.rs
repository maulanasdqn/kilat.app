use serde_json::json;

use super::{build_url, read_page_id};

#[test]
fn build_handle_url() {
    let url = build_url("drinkolipop").expect("a handle must make a URL");
    assert_eq!(url, "https://www.facebook.com/drinkolipop");
}

#[test]
fn read_found_page_id() {
    let extracted = json!({ "script": { "page_id": "162352551085006" } });
    let found = read_page_id(&extracted).expect("the script result must parse");
    assert_eq!(found.as_deref(), Some("162352551085006"));
}

#[test]
fn read_missing_page_id() {
    let extracted = json!({ "script": { "page_id": null } });
    assert_eq!(
        read_page_id(&extracted).expect("the script result must parse"),
        None
    );
}
