use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::brand_profile::format_short_text;
use super::error::DomainError;
use super::media::is_public_key;
use super::post::{Post, PostWords};
use super::post_check::replace_part;
use super::sentences::split_sentences;
use super::video_file::VideoFile;

pub const MAX_SCENES: usize = 5;
const MAX_MIDDLE: usize = 3;
const MAX_WORDS: usize = 160;
const EASY_WORDS: usize = 90;
const LETTERS_PER_SECOND: usize = 14;
const SHORTEST_SCENE: usize = 3;
const LONGEST_SCENE: usize = 12;
const WRONG_COUNT: &str = "A video has 1 to 5 scenes.";
const EMPTY_SCENE: &str = "Write words for each scene.";
const WRONG_PICTURE: &str = "Add the picture again.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct Scene {
    #[serde(default = "Uuid::new_v4")]
    pub id: Uuid,
    pub words: String,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub seconds: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct SceneVideo {
    pub post_id: Uuid,
    pub scenes: Vec<Scene>,
    pub updated_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_words: Option<PostWords>,
    #[serde(default, skip_serializing)]
    pub file: Option<VideoFile>,
}

pub fn count_seconds(words: &str) -> usize {
    let letters = words.chars().count();
    (letters.div_ceil(LETTERS_PER_SECOND) + 1).clamp(SHORTEST_SCENE, LONGEST_SCENE)
}

fn list_middle_sentences(text: &str) -> Vec<String> {
    let sentences = split_sentences(text);
    let is_short = |text: &&String| text.chars().count() <= EASY_WORDS;
    let short: Vec<String> = sentences.iter().filter(is_short).cloned().collect();
    let chosen = if short.is_empty() { sentences } else { short };
    chosen.into_iter().take(MAX_MIDDLE).collect()
}

impl Scene {
    pub fn build(words: &str, image_key: Option<&String>) -> Self {
        let words = format_short_text(words, MAX_WORDS);
        Self {
            id: Uuid::new_v4(),
            seconds: count_seconds(&words),
            words,
            image_key: image_key.cloned(),
        }
    }

    fn build_clean(&self) -> Result<Self, DomainError> {
        let words = format_short_text(&self.words, MAX_WORDS);
        if words.is_empty() {
            return Err(DomainError::InvalidInput(EMPTY_SCENE.to_string()));
        }
        if self
            .image_key
            .as_ref()
            .is_some_and(|key| !is_public_key(key))
        {
            return Err(DomainError::InvalidInput(WRONG_PICTURE.to_string()));
        }
        Ok(Self {
            seconds: count_seconds(&words),
            words,
            ..self.clone()
        })
    }
}

impl SceneVideo {
    pub fn build((post, photos): (&Post, &[String]), now: DateTime<Utc>) -> Self {
        let words = &post.words;
        let mut lines = vec![words.first_line.clone()];
        lines.extend(list_middle_sentences(&words.text));
        lines.push(words.last_line.clone());
        lines.retain(|line| !line.trim().is_empty());
        lines.dedup();
        let rows = lines.iter().enumerate();
        let scenes = rows.map(|(place, line)| {
            let photo = place.checked_rem(photos.len());
            Scene::build(line, photo.and_then(|place| photos.get(place)))
        });
        Self {
            post_id: post.id,
            scenes: scenes.collect(),
            updated_at: now,
            post_words: Some(post.words.clone()),
            file: None,
        }
    }

    pub fn build_changed(&self, scenes: &[Scene], now: DateTime<Utc>) -> Result<Self, DomainError> {
        if scenes.is_empty() || scenes.len() > MAX_SCENES {
            return Err(DomainError::InvalidInput(WRONG_COUNT.to_string()));
        }
        let scenes: Result<Vec<Scene>, DomainError> =
            scenes.iter().map(Scene::build_clean).collect();
        Ok(Self {
            scenes: scenes?,
            updated_at: now,
            ..self.clone()
        })
    }

    #[must_use]
    pub fn build_replaced(&self, old: &str, new: &str) -> Self {
        let mut scenes = self.scenes.clone();
        for scene in &mut scenes {
            scene.words = replace_part(&scene.words, old, new);
            scene.seconds = count_seconds(&scene.words);
        }
        scenes.retain(|scene| !scene.words.is_empty());
        Self {
            scenes,
            ..self.clone()
        }
    }

    #[must_use]
    pub fn build_with_picture(self, (old, new): (&str, &str), now: DateTime<Utc>) -> Self {
        let mut scenes = self.scenes;
        for scene in &mut scenes {
            if scene.image_key.as_deref() == Some(old) {
                scene.image_key = Some(new.to_string());
            }
        }
        Self {
            scenes,
            updated_at: now,
            ..self
        }
    }

    pub fn has_old_words(&self, post: &Post) -> bool {
        let words = self.post_words.as_ref();
        words.is_some_and(|words| *words != post.words)
    }

    pub fn has_same_scenes(&self, scenes: &[Scene]) -> bool {
        let is_same = |(old, new): (&Scene, &Scene)| {
            old.id == new.id && old.words == new.words && old.image_key == new.image_key
        };
        self.scenes.len() == scenes.len() && self.scenes.iter().zip(scenes).all(is_same)
    }

    pub fn build_words(&self) -> PostWords {
        let lines = self.scenes.iter().map(|scene| scene.words.clone());
        PostWords {
            text: lines.collect::<Vec<String>>().join("\n"),
            ..PostWords::default()
        }
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod tests;
