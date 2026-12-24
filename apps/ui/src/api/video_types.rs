use serde::Deserialize;
use serde::Serialize;

use crate::api::media::find_image_source;
use crate::api::post_types::PostClaim;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoMaker {
    Open,
    #[default]
    Closed,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub words: String,
    pub image_key: Option<String>,
    #[serde(default)]
    pub seconds: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostVideo {
    pub post_id: String,
    pub title: String,
    pub seconds: u32,
    pub max_scenes: usize,
    pub claims: Vec<PostClaim>,
    pub scenes: Vec<Scene>,
}

impl Scene {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), None)
    }

    pub fn is_empty(&self) -> bool {
        self.words.trim().is_empty()
    }
}
