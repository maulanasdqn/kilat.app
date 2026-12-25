use super::*;

fn build_words(first_line: &str) -> PostWords {
    PostWords {
        first_line: first_line.to_string(),
        text: "We roast on Monday.".to_string(),
        last_line: String::new(),
    }
}

#[test]
fn hide_words_after_change() {
    let post = Post {
        words: build_words("Fresh beans"),
        ..Post::build_test()
    };
    let short = PostWords::build_plain("Fresh beans on Monday.");
    let post = post.build_place_words((PostPlace::X, short.clone()));
    assert_eq!(post.find_place_words(PostPlace::X), Some(&short));
    assert_eq!(post.find_place_words(PostPlace::Threads), None);
    let changed = Post {
        words: build_words("New beans"),
        ..post
    };
    assert_eq!(changed.find_place_words(PostPlace::X), None);
    let next = changed.build_place_words((PostPlace::X, short));
    assert_eq!(next.place_words.len(), 1);
}

#[test]
fn reject_long_words() {
    let words = PostWords::build_plain(&"a".repeat(281));
    let error = validate_length(PostPlace::X, &words).expect_err("The words are too long.");
    assert!(error
        .to_string()
        .contains("X takes 280 letters. Your text has 281."));
    assert!(validate_length(PostPlace::Threads, &words).is_ok());
    assert_eq!(build_words("Hi").count_letters(), 23);
}
