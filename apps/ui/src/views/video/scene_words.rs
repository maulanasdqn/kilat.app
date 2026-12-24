use crate::api::post_types::PostClaim;
use crate::api::video_types::PostVideo;
use crate::api::video_types::Scene;
use crate::views::video::scene_saver::SaveState;

const LAST_SCENE: &str = "A video has one scene or more. Change the words instead";
const EMPTY_SCENE: &str = "Write words for each scene, or delete the scene";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneMove {
    Up,
    Down,
}

pub fn move_scene(scenes: &mut [Scene], place: usize, way: SceneMove) -> usize {
    let other = match way {
        SceneMove::Up => place.saturating_sub(1),
        SceneMove::Down => (place + 1).min(scenes.len().saturating_sub(1)),
    };
    if place < scenes.len() {
        scenes.swap(place, other);
    }
    other
}

pub fn set_scene_picture(scenes: &mut [Scene], place: usize, image_key: &str) {
    for (index, scene) in scenes.iter_mut().enumerate() {
        if index == place || scene.image_key.is_none() {
            scene.image_key = Some(image_key.to_string());
        }
    }
}

pub fn merge_scenes(local: &[Scene], saved: &[Scene]) -> Vec<Scene> {
    let has_same_words = |local: &Scene, saved: &Scene| {
        let mut words = saved.words.split_whitespace();
        local.words.split_whitespace().eq(&mut words)
    };
    let rows = saved.iter().enumerate();
    let rows = rows.map(|(place, saved)| match local.get(place) {
        Some(local) if has_same_words(local, saved) => Scene {
            words: local.words.clone(),
            ..saved.clone()
        },
        _ => saved.clone(),
    });
    rows.collect()
}

pub fn restore_scene(scenes: &mut Vec<Scene>, (place, scene): (usize, Scene), max: usize) {
    let is_back = scenes.iter().any(|other| other.id == scene.id);
    if scenes.len() < max && !is_back {
        scenes.insert(place.min(scenes.len()), scene);
    }
}

pub fn format_save_state(state: SaveState) -> &'static str {
    match state {
        SaveState::Saved => "Saved",
        SaveState::Typing => "Not saved yet",
        SaveState::Saving => "kilat saves your video…",
    }
}

pub fn find_scene_problem(scenes: &[Scene]) -> Option<&'static str> {
    if scenes.is_empty() {
        return Some(LAST_SCENE);
    }
    scenes.iter().any(Scene::is_empty).then_some(EMPTY_SCENE)
}

pub fn build_next_scene(scenes: &[Scene]) -> Scene {
    let image_key = scenes.last().and_then(|scene| scene.image_key.clone());
    Scene {
        image_key,
        ..Scene::default()
    }
}

pub fn format_length(scenes: &[Scene]) -> String {
    let seconds: u32 = scenes.iter().map(|scene| scene.seconds).sum();
    let count = scenes.len();
    let word = if count == 1 { "scene" } else { "scenes" };
    format!("{count} {word}, {seconds} seconds. Tap one to change it")
}

pub fn format_scene_line(scene: &Scene) -> String {
    let picture = if scene.image_key.is_some() {
        "Your photo"
    } else {
        "No photo yet"
    };
    if scene.seconds == 0 {
        return picture.to_string();
    }
    format!("{picture}, {} seconds", scene.seconds)
}

pub fn find_claim_place(video: &PostVideo, claim: &PostClaim) -> Option<usize> {
    let mut scenes = video.scenes.iter();
    scenes.position(|scene| scene.words.contains(&claim.sentence))
}

#[cfg(test)]
#[path = "scene_words_tests.rs"]
mod tests;
