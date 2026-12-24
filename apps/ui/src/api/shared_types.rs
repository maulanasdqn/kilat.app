use serde::{Deserialize, Serialize};

use crate::api::ad_types::Ad;
use crate::api::media::find_image_source;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SharedItem {
    pub id: String,
    pub title: String,
    pub image_url: Option<String>,
    pub image_key: Option<String>,
    pub ad: Option<Ad>,
    pub note: Option<String>,
    pub is_liked: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SharedBoard {
    pub name: String,
    pub brand_name: String,
    pub items: Vec<SharedItem>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct LikeDraft {
    pub bookmark_id: String,
    pub visitor_id: String,
    pub is_liked: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CommentDraft {
    pub bookmark_id: String,
    pub visitor_id: String,
    pub name: String,
    pub text: String,
}

impl SharedItem {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }
}
