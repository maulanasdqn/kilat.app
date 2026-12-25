use serde::Deserialize;

use crate::api::media::find_image_source;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowPlace {
    BottomLeft,
    BottomRight,
    MiddleLeft,
    MiddleRight,
    TopCenter,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LookRow {
    pub lines: Vec<String>,
    pub size: u32,
    pub weight: u32,
    pub place: RowPlace,
    pub left: u32,
    pub top: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct LookPhoto {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    pub has_motion: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SceneLook {
    pub seconds: u32,
    pub image_key: Option<String>,
    pub back: String,
    pub paint: String,
    pub photo: Option<LookPhoto>,
    pub shade_top: Option<u32>,
    pub rows: Vec<LookRow>,
}

impl SceneLook {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), None)
    }
}
