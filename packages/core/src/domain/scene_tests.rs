use super::*;

const KEY: &str = "images/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const OTHER: &str = "images/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn build_post(text: &str) -> Post {
    let mut post = Post::build_test();
    post.words = PostWords {
        first_line: "When were your beans roasted?".to_string(),
        text: text.to_string(),
        last_line: "Try one bag".to_string(),
    };
    post
}

fn list_words(video: &SceneVideo) -> Vec<&str> {
    let scenes = video.scenes.iter();
    scenes.map(|scene| scene.words.as_str()).collect()
}

#[test]
fn build_scenes_of_post() {
    let long = "a ".repeat(50);
    let text = format!("Most bags do not say it.\n{long}.\nOurs do. One. Two.");
    let video = SceneVideo::build(
        (&build_post(&text), &[KEY.to_string(), OTHER.to_string()]),
        Utc::now(),
    );
    let wanted = [
        "When were your beans roasted?",
        "Most bags do not say it.",
        "Ours do.",
        "One.",
        "Try one bag",
    ];
    assert_eq!(list_words(&video), wanted);
    let keys = video.scenes.iter().map(|scene| scene.image_key.as_deref());
    let keys: Vec<Option<&str>> = keys.collect();
    assert_eq!(keys, [KEY, OTHER, KEY, OTHER, KEY].map(Some));
    let long = format!("{long}.");
    let video = SceneVideo::build((&build_post(&long), &[]), Utc::now());
    assert_eq!(video.scenes.len(), 3);
    assert!(!video.scenes.iter().any(|scene| scene.image_key.is_some()));
}

#[test]
fn count_seconds_of_words() {
    assert_eq!(count_seconds("Ours do."), 3);
    assert_eq!(count_seconds(&"a".repeat(50)), 5);
    assert_eq!(count_seconds(&"a".repeat(160)), 12);
}

#[test]
fn save_changed_scenes() {
    let video = SceneVideo::build((&build_post("Ours do."), &[KEY.to_string()]), Utc::now());
    let mut scenes = video.scenes.clone();
    scenes.swap(0, 1);
    scenes[0].words = "  Ours   always do. ".to_string();
    let changed = video.build_changed(&scenes, Utc::now());
    let changed = changed.expect("The scenes are not valid.");
    assert_eq!(changed.scenes[0].words, "Ours always do.");
    assert_eq!(changed.scenes[1], video.scenes[0]);
    let first = changed.build_words().text;
    assert!(first.starts_with("Ours always do.\nWhen were"));
}

#[test]
fn reject_wrong_scenes() {
    let video = SceneVideo::build((&build_post("Ours do."), &[KEY.to_string()]), Utc::now());
    let read = |scenes: &[Scene]| video.build_changed(scenes, Utc::now()).is_err();
    assert!(read(&[]));
    assert!(read(&vec![video.scenes[0].clone(); 6]));
    let mut scene = video.scenes[0].clone();
    scene.words = "  ".to_string();
    assert!(read(&[scene.clone()]));
    scene.words = "Fresh".to_string();
    scene.image_key = Some("mail/secret".to_string());
    assert!(read(&[scene]));
}

#[test]
fn remove_sentence_of_scene() {
    let mut video = SceneVideo::build((&build_post("Ours do."), &[KEY.to_string()]), Utc::now());
    video.scenes[0].words = "Fresh beans. We sold 900 bags.".to_string();
    let changed = video.build_replaced("We sold 900 bags.", "");
    assert_eq!(
        list_words(&changed),
        ["Fresh beans.", "Ours do.", "Try one bag"]
    );
    let changed = changed.build_replaced("Ours do.", "");
    assert_eq!(list_words(&changed), ["Fresh beans.", "Try one bag"]);
}

#[test]
fn find_old_words() {
    let mut post = build_post("Ours do.");
    let video = SceneVideo::build((&post, &[]), Utc::now());
    assert!(!video.has_old_words(&post) && video.has_same_scenes(&video.scenes));
    post.words.text = "Ours always do.".to_string();
    assert!(video.has_old_words(&post) && !video.has_same_scenes(&[]));
}
