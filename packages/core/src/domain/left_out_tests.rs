use super::*;
use crate::domain::post::ChangeRequest;
use crate::domain::post_port::PostFacts;

fn build_list(parts: &[&str]) -> Vec<String> {
    parts.iter().map(ToString::to_string).collect()
}

fn build_request(product: &str) -> WriteRequest {
    WriteRequest {
        facts: PostFacts {
            product: product.to_string(),
            ..PostFacts::default()
        },
        left_out: build_list(&["cheap", "health claims"]),
        ..WriteRequest::default()
    }
}

#[test]
fn find_whole_words_only() {
    let list = build_list(&["joke", "art", "health claims"]);
    let text = "No Jokes, only articles about HEALTH claims!";
    assert_eq!(find_left_out(text, &list), ["joke", "health claims"]);
    assert!(find_left_out("Claims about health", &list).is_empty());
}

#[test]
fn build_list_from_text() {
    let parts = build_list(&["cheap", " politics ; Cheap", "", "health\nclaims, "]);
    let built = build_left_out(&parts);
    assert_eq!(built, ["cheap", "politics", "health", "claims"]);
    let many: Vec<String> = (0..21).map(|number| format!("word {number}")).collect();
    assert!(validate_left_out(&build_left_out(&many)).is_err());
    assert!(validate_left_out(&many[..20]).is_ok());
}

#[test]
fn accept_name_of_product() {
    let words = PostWords {
        first_line: "Cheap Monday jeans".into(),
        ..PostWords::default()
    };
    assert_eq!(build_request("Jeans").find_wrong_words(&words), ["cheap"]);
    let named = build_request("Cheap Monday jeans");
    assert!(named.find_wrong_words(&words).is_empty());
}

#[test]
fn accept_wish_of_owner() {
    let words = PostWords {
        first_line: "Fresh".into(),
        text: "It is cheap.".into(),
        ..PostWords::default()
    };
    let build = |change, wish: Option<&str>| WriteRequest {
        change: Some((
            ChangeRequest {
                change,
                wish: wish.map(str::to_string),
            },
            words.clone(),
        )),
        ..build_request("Jeans")
    };
    let wish = build(PostChange::Wish, Some("Say that it is cheap"));
    assert!(wish.find_wrong_words(&words).is_empty());
    let line = build(PostChange::FirstLine, None);
    assert!(line.find_wrong_words(&words).is_empty());
    let shorter = build(PostChange::Shorter, None);
    assert_eq!(shorter.find_wrong_words(&words), ["cheap"]);
}
