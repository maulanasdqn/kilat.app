use super::*;

#[test]
fn find_words_in_draft() {
    let empty = PostRequest {
        ad_id: Some("7".to_string()),
        idea: Some(String::new()),
        ..PostRequest::default()
    };
    assert!(!has_words(&empty));
    let picture = PostRequest {
        image_key: Some("a.png".to_string()),
        ..empty.clone()
    };
    let idea = PostRequest {
        idea: Some("Decaf".to_string()),
        ..empty
    };
    assert!(has_words(&picture) && has_words(&idea));
}
