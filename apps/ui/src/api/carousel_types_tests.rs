use serde_json::json;

use super::*;

fn build_post(count: usize, is_used: bool) -> Post {
    let card =
        json!({ "large": "Fresh & new", "small": "", "color": "#141414", "image_key": null });
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "Our week", "price": null, "currency": "",
            "image_url": null, "image_key": "images/a" },
        "words": { "first_line": "", "text": "One", "last_line": "" },
        "claims": [], "changes_left": 0, "sentence_count": 1,
        "carousel": { "state": "ready", "problem": null, "cards": vec![card; count], "turn": 0,
            "brand": "Glow", "colors": [{ "name": "Dark", "color": "#141414" }],
            "is_used": is_used, "started_at": "2026-12-01T10:00:00Z",
            "updated_at": "2026-12-01T10:00:01.5Z" },
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

#[test]
fn list_pictures_in_order() {
    let paths = build_post(6, true).list_card_paths(Some(PostPlace::Instagram));
    assert_eq!(paths.len(), 6);
    assert_eq!(
        paths[0],
        "/api/v1/posts/p1/carousel/0?version=20261201T1000015Z"
    );
    let paths = build_post(6, true).list_card_paths(Some(PostPlace::X));
    let places: Vec<&str> = paths.iter().filter_map(|path| path.get(26..27)).collect();
    assert_eq!(places, ["0", "1", "2", "5"]);
}

#[test]
fn use_one_picture() {
    let post = build_post(5, false);
    assert!(post.find_carousel().is_none() && post.list_card_paths(None).is_empty());
    let post = build_post(5, true);
    assert!(post.list_card_paths(Some(PostPlace::Wordpress)).is_empty());
    assert!(build_post(0, true).find_carousel().is_none());
}

#[test]
fn build_preview() {
    let post = build_post(2, true);
    let card = post
        .find_carousel()
        .map(|carousel| carousel.cards[0].clone());
    let path = post.build_preview_path((1, &card.expect("The carousel has no picture.")));
    assert!(path.contains("place=1&large=Fresh%20%26%20new&small=&color=%23141414"));
}

#[test]
fn list_cards_for_place() {
    let post = build_post(5, true);
    let cards = post.list_place_cards(Some(PostPlace::X));
    let places: Vec<usize> = cards.iter().map(|(card, _)| *card).collect();
    assert_eq!(places, [0, 1, 2, 4]);
    assert_eq!(post.count_cards(), 5);
    assert!(!post.is_making_cards() && post.find_card_problem().is_none());
}

#[test]
fn find_lost_cards() {
    let mut post = build_post(0, true);
    assert!(!post.has_lost_cards());
    let carousel = post.carousel.as_mut().expect("The post has no carousel.");
    carousel.state = PostState::Failed;
    carousel.problem = Some("kilat could not make the pictures.".to_string());
    assert!(!post.has_lost_cards());
    post.article.copy_of = Some("p0".to_string());
    assert!(post.has_lost_cards());
}

#[test]
fn find_wanted_cards() {
    let mut post = build_post(0, true);
    let carousel = post.carousel.as_mut().expect("The post has no carousel.");
    carousel.state = PostState::Failed;
    carousel.is_wanted = true;
    carousel.problem = Some("kilat did not make the pictures yet.".to_string());
    assert!(post.has_lost_cards());
    let line = "kilat did not make the pictures yet. You did not pay for them";
    assert_eq!(post.find_card_problem().as_deref(), Some(line));
}

#[test]
fn show_next_step() {
    let mut post = build_post(0, true);
    let carousel = post.carousel.as_mut().expect("The post has no carousel.");
    carousel.state = PostState::Failed;
    carousel.is_wanted = true;
    let problem =
        "kilat did not make the pictures yet, because your site does not say each sentence.";
    carousel.problem = Some(problem.to_string());
    assert_eq!(post.find_card_problem().as_deref(), Some(CARDS_NEXT));
    let claim = serde_json::from_value(serde_json::json!({ "sentence": "It never breaks" }));
    post.claims = vec![claim.expect("The claim is not valid.")];
    let line = post.find_card_problem().unwrap_or_default();
    assert!(line.starts_with(problem));
}
