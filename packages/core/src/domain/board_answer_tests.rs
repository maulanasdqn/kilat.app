use super::*;

fn build_comment(name: &str, text: &str) -> CommentDraft {
    CommentDraft {
        bookmark_id: Uuid::new_v4(),
        visitor_id: Uuid::new_v4(),
        name: name.into(),
        text: text.into(),
    }
}

#[test]
fn validate_trims_comment() {
    let saved = validate_comment(&build_comment(" Jo ", " Use the second one "))
        .expect("The comment was rejected.");
    assert_eq!(
        (saved.name.as_str(), saved.text.as_str()),
        ("Jo", "Use the second one")
    );
}

#[test]
fn validate_rejects_bad_comments() {
    assert!(validate_comment(&build_comment("Jo", " ")).is_err());
    assert!(validate_comment(&build_comment("Jo", &"x".repeat(501))).is_err());
    assert!(validate_comment(&build_comment(&"x".repeat(61), "Good")).is_err());
}
