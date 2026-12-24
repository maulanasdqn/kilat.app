use serde::{Deserialize, Serialize};

use super::post::{Post, PostClaim, PostProof};
use super::post_check::split_sentences;
use super::scene::{Scene, SceneVideo};
use super::video_file::{FileState, VideoFile};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct VideoWords {
    pub sentences: Vec<String>,
    pub claims: Vec<PostClaim>,
}

fn list_scene_sentences(scenes: &[Scene]) -> Vec<String> {
    let words = scenes.iter().map(|scene| scene.words.as_str());
    words.flat_map(split_sentences).collect()
}

fn has_older_file(file: &VideoFile) -> bool {
    file.state != FileState::Ready && file.key.is_some()
}

impl VideoWords {
    #[must_use]
    pub fn build_current(&self, video: &SceneVideo) -> Self {
        let mut sentences = list_scene_sentences(&video.scenes);
        if let Some(file) = &video.file {
            sentences.extend(list_scene_sentences(&file.scenes));
            if has_older_file(file) {
                sentences.extend(self.sentences.clone());
            }
        }
        sentences.sort_unstable();
        sentences.dedup();
        let mut claims = self.claims.clone();
        claims.retain(|claim| sentences.contains(&claim.sentence));
        Self { sentences, claims }
    }

    #[must_use]
    pub fn build_proven(&self, proofs: &[PostProof]) -> Self {
        let has_proof =
            |claim: &PostClaim| proofs.iter().any(|proof| proof.sentence == claim.sentence);
        let mut claims = self.claims.clone();
        claims.retain(|claim| !has_proof(claim));
        Self {
            claims,
            ..self.clone()
        }
    }
}

impl Post {
    pub fn has_open_claim(&self) -> bool {
        !self.claims.is_empty() || !self.video.claims.is_empty()
    }
}

#[cfg(test)]
#[path = "post_video_tests.rs"]
mod tests;
