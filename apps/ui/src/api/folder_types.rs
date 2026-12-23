use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Folder {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub bookmark_count: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Bookmark {
    pub id: String,
    pub kind: String,
    pub target_id: String,
    pub title: String,
    pub image_url: Option<String>,
    pub link: Option<String>,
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
