use chrono::{TimeZone, Utc};

use super::*;
use crate::domain::article::{ArticlePart, ArticleWords, ArticleWork};
use crate::domain::moved_work::{MovedWork, WorkFile, WorkType, CLIP_NAME};
use crate::domain::post_place::{PostPlace, PostedPlace};

fn build_post() -> Post {
    let mut post = Post::build_test();
    post.created_at = Utc
        .with_ymd_and_hms(2026, 12, 20, 9, 0, 0)
        .single()
        .expect("The day is not valid.");
    post.words.first_line = "Fresh beans/today".to_string();
    post.words.text = "We roast each morning.".to_string();
    post.product.title = "House Blend".to_string();
    post.product.image_key = Some("images/a".to_string());
    post
}

fn build_video(post: &Post) -> SceneVideo {
    let shop = "images/a".to_string();
    let own = "images/b".to_string();
    SceneVideo {
        post_id: post.id,
        scenes: vec![
            Scene::build("Look at the date.", Some(&shop)),
            Scene::build("Taste it.", Some(&own)),
        ],
        updated_at: Utc::now(),
        post_words: None,
        file: None,
    }
}

fn read_words(entries: &[WorkEntry]) -> String {
    match entries.first().map(|entry| &entry.source) {
        Some(WorkSource::Text(text)) => text.clone(),
        _ => panic!("The first file has no words."),
    }
}

#[test]
fn list_words_and_files() {
    let post = build_post();
    let mut used = BTreeSet::new();
    let entries = post.list_work(Some(&build_video(&post)), &mut used);
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    let folder = "2026-12-20 Fresh beans today";
    assert_eq!(
        names,
        [
            format!("{folder}/words.txt"),
            format!("{folder}/photo"),
            format!("{folder}/photo of scene 2"),
        ]
    );
    let next = post.list_work(None, &mut used);
    assert!(next
        .iter()
        .all(|entry| entry.name.starts_with("2026-12-20 Fresh beans today 2/")));
    let text = read_words(&entries);
    assert!(text.starts_with("Fresh beans/today\n\nWe roast each morning.\n"));
    assert!(
        text.contains("\nScene 2 of the video\nTaste it.\n"),
        "{text}"
    );
}

#[test]
fn write_places_and_days() {
    let mut post = build_post();
    post.product.image_key = None;
    post.product.image_url = Some("https://shop.example/a.jpg".to_string());
    let day = post.created_at;
    post.posted = vec![PostedPlace::new(PostPlace::Instagram, day)];
    let short = PostWords::build_plain("Fresh today");
    let post = post.build_place_words((PostPlace::X, short));
    let text = read_words(&post.list_work(None, &mut BTreeSet::new()));
    assert!(
        text.contains("Went out on Instagram: 2026-12-20\n"),
        "{text}"
    );
    assert!(text.contains("\nWords for X\n\nFresh today\n"), "{text}");
    assert!(text.contains("Photo: https://shop.example/a.jpg\n"));
    assert!(post.has_work() && !Post::build_test().has_work());
}

#[test]
fn split_moved_files() {
    let mut post = build_post();
    let build_file = |name: &str| WorkFile {
        key: format!("moved/{name}"),
        name: name.to_string(),
    };
    post.moved = Some(MovedWork {
        kind: WorkType::ShortVideo,
        parts: Vec::new(),
        files: vec![build_file("1.png"), build_file(CLIP_NAME)],
        is_fixed: false,
        copy_of: None,
    });
    let entries = post.list_work(None, &mut BTreeSet::new());
    let names = entries.iter().map(|entry| entry.name.rsplit('/').next());
    let names: Vec<&str> = names.flatten().collect();
    assert_eq!(names, ["words.txt", "photo", "picture 1", "video"]);
    let videos = entries.iter().filter(|entry| entry.is_video()).count();
    assert_eq!(videos, 1);
}

#[test]
fn write_whole_article() {
    let build = |heading: &str, text: &str| ArticlePart {
        heading: heading.to_string(),
        text: text.to_string(),
    };
    let article = ArticleWords {
        title: "How long do beans stay fresh?".to_string(),
        parts: vec![
            build("", "Most bags are good for a month."),
            build("Close the bag", "Air makes the taste flat."),
        ],
    };
    let mut post = build_post();
    post.article = Some(ArticleWork::default());
    post.words = article.build_words();
    assert!(post.has_work());
    let text = read_words(&post.list_work(None, &mut BTreeSet::new()));
    let parts = article.parts.iter();
    let parts = parts.flat_map(|part| [&part.heading, &part.text]);
    for words in parts.chain([&article.title]) {
        assert!(text.contains(words.as_str()), "{words} {text}");
    }
    assert!(!text.to_lowercase().contains("credit"), "{text}");
}
