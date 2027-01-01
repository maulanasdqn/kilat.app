use serde::{Deserialize, Serialize};

use crate::api::ad_types::Ad;
use crate::api::media::find_image_source;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub bookmark_count: i64,
    #[serde(default)]
    pub share_token: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub folder_id: String,
    pub kind: String,
    pub target_id: String,
    pub title: String,
    pub image_url: Option<String>,
    #[serde(default)]
    pub image_key: Option<String>,
    #[serde(default)]
    pub ad: Option<Ad>,
    #[serde(default)]
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SavedRef {
    pub id: String,
    pub folder_id: String,
    pub kind: String,
    pub target_id: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SavedItem {
    pub folder: Folder,
    pub bookmark: Bookmark,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SavedVersions {
    pub folder: Folder,
    pub bookmarks: Vec<Bookmark>,
    pub saved_before: usize,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct BoardAnswer {
    pub id: String,
    pub bookmark_id: String,
    pub kind: String,
    pub name: Option<String>,
    pub text: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct AdPost {
    pub id: String,
    pub ad_id: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Board {
    pub folder: Folder,
    pub items: Vec<Bookmark>,
    pub answers: Vec<BoardAnswer>,
    #[serde(default)]
    pub posts: Vec<AdPost>,
    pub can_share: bool,
}

impl Board {
    pub fn find_post(&self, ad_id: &str) -> Option<String> {
        let found = self.posts.iter().find(|post| post.ad_id == ad_id);
        found.map(|post| post.id.clone())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BookmarkDraft {
    pub kind: &'static str,
    pub target_id: String,
    pub title: String,
    pub image_url: Option<String>,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FolderDraft {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NoteDraft {
    pub note: String,
}

impl Bookmark {
    pub fn image_source(&self) -> Option<String> {
        find_image_source(self.image_key.as_deref(), self.image_url.as_deref())
    }

    pub fn build_saved(&self) -> SavedRef {
        SavedRef {
            id: self.id.clone(),
            folder_id: self.folder_id.clone(),
            kind: self.kind.clone(),
            target_id: self.target_id.clone(),
        }
    }
}
