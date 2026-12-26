use super::*;
use crate::domain::blog_article::build_article;
use crate::domain::post::{Post, PostState};
use crate::domain::post_check::replace_sentence;
use chrono::{Duration, Utc};

const LINE: &str = "We roast on Monday.";

fn build_part(heading: &str, text: &str) -> ArticlePart {
    ArticlePart {
        heading: heading.to_string(),
        text: text.to_string(),
    }
}

fn build_words() -> ArticleWords {
    ArticleWords {
        title: " How old is  a bag? ".to_string(),
        parts: vec![
            build_part("", "Look at the day.\n\n\n\nIt is on the bag."),
            build_part("Why 3 days", LINE),
            build_part("Empty", " "),
        ],
    }
}

fn build_post(words: &ArticleWords) -> Post {
    let words = words.build_clean().expect("The article is not valid.");
    Post {
        words: words.build_words(),
        article: Some(ArticleWork::default().build_with(&words)),
        ..Post::build_test()
    }
}

#[test]
fn split_article_parts() {
    let post = build_post(&build_words());
    assert_eq!(post.words.first_line, "How old is a bag?");
    let parts = post.list_article_parts();
    let first = build_part("", "Look at the day.\n\nIt is on the bag.");
    assert_eq!(parts, [first, build_part("Why 3 days", LINE)]);
    assert!(Post::build_test().list_article_parts().is_empty());
}

#[test]
fn reject_wrong_articles() {
    let empty = ArticleWords {
        title: String::new(),
        ..build_words()
    };
    assert!(empty.build_clean().is_err());
    let long = ArticleWords {
        parts: vec![build_part("", &"a".repeat(MAX_ARTICLE + 1))],
        ..build_words()
    };
    assert!(long.build_clean().is_err());
    let many = ArticleWords {
        parts: vec![build_part("", LINE); MAX_PARTS + 1],
        ..build_words()
    };
    assert!(many.build_clean().is_err());
}

fn remove_text(old: &str) -> Vec<ArticlePart> {
    let post = build_post(&build_words()).build_new_sentence(old, "");
    let words = replace_sentence(&post.words, old, "");
    let words = post.build_words(&words).expect("The words are not valid.");
    Post { words, ..post }.list_article_parts()
}

#[test]
fn remove_sentence_of_part() {
    let first = build_part("", "Look at the day.\n\nIt is on the bag.");
    assert_eq!(remove_text(LINE), [first]);
    let whole = build_part(
        "",
        &format!("Look at the day.\n\nIt is on the bag.\n\n{LINE}"),
    );
    assert_eq!(remove_text("Why 3 days"), [whole]);
}

#[test]
fn build_page_with_headings() {
    let mut post = build_post(&build_words());
    post.product.title = "House <Blend>".to_string();
    post.product.link = Some("https://glow.com/p".to_string());
    let article = build_article(&post, None);
    assert_eq!(article.title, "How old is a bag?");
    let lines = [
        "<p>Look at the day.</p>",
        "<p>It is on the bag.</p>",
        "<h2>Why 3 days</h2>",
        "<p>We roast on Monday.</p>",
        "<p><a href=\"https://glow.com/p\">House &lt;Blend&gt;</a></p>",
    ];
    assert_eq!(article.html, lines.join("\n"));
}

#[test]
fn validate_article_places() {
    let post = build_post(&build_words());
    assert!(post.validate_places(&[PostPlace::Wordpress]).is_ok());
    let places = [PostPlace::Wordpress, PostPlace::Facebook];
    assert!(post.validate_places(&places).is_err());
    assert!(Post::build_test().validate_places(&places).is_ok());
}

#[test]
fn count_reading_minutes() {
    let build = |count: usize| PostWords {
        text: "word ".repeat(count),
        ..PostWords::default()
    };
    assert_eq!(build(10).count_minutes(), 1);
    assert_eq!(build(401).count_minutes(), 3);
}

#[test]
fn wait_longer_for_article() {
    let started_at = Utc::now() - Duration::minutes(ARTICLE_MINUTES - 1);
    let mut post = Post {
        state: PostState::Writing,
        started_at,
        ..Post::build_test()
    };
    assert!(post.is_late(Utc::now()));
    post.article = Some(ArticleWork::default());
    assert!(!post.is_late(Utc::now()));
}
