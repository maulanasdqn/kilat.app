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

fn build_words(first_line: &str, text: &str) -> PostWords {
    PostWords {
        first_line: first_line.into(),
        text: text.into(),
        last_line: "Try it today".into(),
    }
}

#[test]
fn replace_wrong_line_only() {
    let wrong = build_list(&["cheap"]);
    let wrong = LeftOut::build(&wrong, "English");
    let old = build_words(
        "Fresh beans?",
        "They can be cheap, too.\nOurs leave on Monday.",
    );
    assert_eq!(old.list_left_lines(wrong), [WordLine::Text]);
    let new = build_words("Other line", "They cost less.\nOurs go out soon.");
    let changed = old.replace_lines(&new, wrong);
    assert_eq!(
        changed,
        Some(build_words(
            "Fresh beans?",
            "They cost less.\nOurs leave on Monday."
        ))
    );
    let longer = build_words("Other", "They cost less. Really. Ours go out soon.");
    assert_eq!(old.replace_lines(&longer, wrong), None);
    assert_eq!(
        old.replace_lines(&PostWords::default(), wrong),
        Some(old.clone())
    );
}

#[test]
fn accept_own_words() {
    let list = build_list(&["cheap", "politics"]);
    let post = Post {
        words: build_words("Fresh", "No politics here."),
        ..Post::default()
    };
    let post = post.build_with_own(("No politics here.", "Cheap politics"), &list);
    assert_eq!(post.kept_words, ["cheap"]);
    let post = post.build_with_kept(list.clone());
    assert_eq!(post.kept_words, ["cheap", "politics"]);
    assert!(post.list_open_parts(&list).is_empty());
}

#[test]
fn accept_question_of_buyer() {
    let words = build_words("Are cheap beans bad?", "It depends.");
    let request = WriteRequest {
        question: Some("Are cheap beans bad?".into()),
        ..build_request("Beans")
    };
    assert!(request.find_wrong_words(&words).is_empty());
    assert_eq!(request.find_wished_words(&words), ["cheap"]);
}

#[test]
fn accept_own_ending() {
    let list = build_list(&["billig"]);
    let post = Post {
        words: build_words("Frisch", "Billige Bohnen."),
        language: "German".into(),
        ..Post::default()
    };
    let post = post.build_with_own(("Frische Bohnen.", "Billige Bohnen."), &list);
    assert_eq!(post.kept_words, ["billig"]);
}
