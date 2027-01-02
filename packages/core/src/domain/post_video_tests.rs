use chrono::Utc;

use super::*;
use crate::domain::post_price::{build_price_post, PriceDoubt, ProductRead};
use crate::domain::product_stock::ProductStock;

const OLD: &str = "Fresh coffee for $14.";
const NEW: &str = "Fresh coffee for $17.";

fn build_video(words: &str) -> SceneVideo {
    let mut post = Post::build_test();
    post.words.first_line = words.to_string();
    SceneVideo::build((&post, &[]), Utc::now())
}

fn build_file(words: &str, state: FileState) -> VideoFile {
    let file = VideoFile::build(&build_video(words), None);
    let key = Some("videos/a.mp4".to_string());
    VideoFile { state, key, ..file }
}

fn build_post(video: &SceneVideo) -> Post {
    let mut post = Post::build_test();
    post.product.price = Some(1_400);
    post.product.currency = "USD".to_string();
    post.product.link = Some("https://glow.com/products/house".to_string());
    post.words.first_line = "Fresh coffee.".to_string();
    post.video = post.video.build_current(video);
    post
}

#[test]
fn find_price_in_scene() {
    let now = Utc::now();
    let video = build_video(OLD);
    assert!(!build_post(&build_video("Fresh coffee.")).is_price_old(now));
    let post = build_post(&video);
    assert!(post.is_price_old(now));
    let read = ProductRead::Found {
        price: 1_700,
        choices: String::new(),
        description: String::new(),
        photos: Vec::new(),
        stock: ProductStock::default(),
    };
    let post = build_price_post(post, &read, now);
    assert!(post.claims.is_empty() && post.has_open_claim());
    let claim = &post.video.claims[0];
    assert_eq!(claim.true_sentence.as_deref(), Some(NEW));
    let doubt = claim.price.map(|price| price.doubt);
    assert_eq!(doubt, Some(PriceDoubt::Changed));
    let fixed = video.build_replaced(OLD, NEW);
    assert_eq!(fixed.scenes[0].words, NEW);
    assert!(post.video.build_current(&fixed).claims.is_empty());
}

#[test]
fn find_price_in_file() {
    let mut video = build_video("Fresh coffee.");
    video.file = Some(build_file(OLD, FileState::Ready));
    let post = build_post(&video);
    assert!(post.is_price_old(Utc::now()));
    video.file = Some(build_file("Fresh coffee.", FileState::Failed));
    let words = post.video.build_current(&video);
    assert!(words.sentences.contains(&OLD.to_string()));
    video.file = Some(build_file("Fresh coffee.", FileState::Ready));
    let words = post.video.build_current(&video);
    assert_eq!(words.sentences, ["Fresh coffee."]);
}

#[test]
fn accept_proven_sentence() {
    let words = VideoWords {
        sentences: vec![OLD.to_string()],
        claims: vec![PostClaim::build(OLD)],
    };
    let proof = PostProof {
        sentence: OLD.to_string(),
        link: None,
    };
    assert!(words.build_proven(&[proof]).claims.is_empty());
    assert_eq!(words.build_proven(&[]), words);
}
