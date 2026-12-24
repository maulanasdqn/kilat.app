use super::*;

fn build_scene(words: &str) -> Scene {
    Scene {
        words: words.to_string(),
        seconds: 4,
        ..Scene::default()
    }
}

#[test]
fn move_scene_in_list() {
    let mut scenes = ["One", "Two"].map(build_scene);
    assert_eq!(move_scene(&mut scenes, 0, SceneMove::Up), 0);
    assert_eq!(move_scene(&mut scenes, 0, SceneMove::Down), 1);
    assert_eq!(scenes[0].words, "Two");
    assert_eq!(move_scene(&mut scenes, 1, SceneMove::Down), 1);
    assert_eq!(scenes[1].words, "One");
}

#[test]
fn find_empty_scene() {
    assert!(find_scene_problem(&[]).is_some());
    assert!(find_scene_problem(&[build_scene("One"), build_scene(" ")]).is_some());
    assert_eq!(find_scene_problem(&[build_scene("One")]), None);
}

#[test]
fn show_scene_lines() {
    let mut scene = build_scene("One");
    assert_eq!(format_scene_line(&scene), "No photo yet, 4 seconds");
    scene.image_key = Some("images/a".to_string());
    assert_eq!(format_scene_line(&scene), "Your photo, 4 seconds");
    let next = build_next_scene(&[scene.clone()]);
    assert_eq!(format_scene_line(&next), "Your photo");
    let length = format_length(&[scene.clone(), scene]);
    assert_eq!(length, "2 scenes, 8 seconds. Tap one to change it");
}

#[test]
fn set_picture_of_scenes() {
    let mut scenes = ["One", "Two", "Three"].map(build_scene);
    scenes[1].image_key = Some("images/a".to_string());
    set_scene_picture(&mut scenes, 0, "images/b");
    let keys = scenes.map(|scene| scene.image_key.unwrap_or_default());
    assert_eq!(keys, ["images/b", "images/a", "images/b"]);
}
