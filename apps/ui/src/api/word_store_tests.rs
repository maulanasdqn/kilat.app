use super::*;
use crate::api::result_types::PostOpening;

#[test]
fn build_key_for_each_place() {
    let mut request = PostRequest::default();
    assert_eq!(build_draft_key(&request), "create");
    request.opening = PostOpening::find("number");
    assert_eq!(build_draft_key(&request), "start:number");
    request.ad_id = Some("7".to_string());
    assert_eq!(build_draft_key(&request), "ad:7");
    request.like_id = Some("8".to_string());
    assert_eq!(build_draft_key(&request), "like:8");
    assert_eq!(
        (build_post_key("7"), build_wish_key("7")),
        ("post:7".into(), "wish:7".into())
    );
}

#[test]
fn build_owner_without_email() {
    let owner = build_owner("Mara@Example.com ");
    assert_eq!(owner, build_owner("mara@example.com"));
    assert_ne!(owner, build_owner("jo@example.com"));
    assert!(!owner.contains("mara"));
}

#[test]
fn read_stored_draft() {
    let draft = StoredDraft {
        request: PostRequest {
            idea: Some("“Decaf” on Friday".to_string()),
            ..PostRequest::default()
        },
        post_id: Some("7".to_string()),
    };
    let text = format_quoted(&draft);
    assert_eq!(serde_json::from_str::<StoredDraft>(&text).ok(), Some(draft));
}
