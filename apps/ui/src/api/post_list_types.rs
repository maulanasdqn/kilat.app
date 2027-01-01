use serde::Deserialize;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostGroup {
    All,
    Ready,
    Planned,
    WentOut,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct PostCounts {
    pub ready: i64,
    #[serde(default)]
    pub failed: i64,
    pub planned: i64,
    pub went_out: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WentOut {
    pub at: String,
    pub places: Vec<PostPlace>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostRow {
    #[serde(flatten)]
    pub post: Post,
    pub went_out: Option<WentOut>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct TopResult {
    pub place: PostPlace,
    pub views: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TopPost {
    #[serde(flatten)]
    pub post: Post,
    pub top: TopResult,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostList {
    pub group: PostGroup,
    pub counts: PostCounts,
    pub has_more: bool,
    #[serde(default)]
    pub top: Vec<TopPost>,
    pub posts: Vec<PostRow>,
}

impl PostGroup {
    pub const TABS: [Self; 3] = [Self::Ready, Self::Planned, Self::WentOut];

    pub fn get_key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Ready => "ready",
            Self::Planned => "planned",
            Self::WentOut => "went_out",
        }
    }

    pub fn get_name(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Ready => "Ready",
            Self::Planned => "Planned",
            Self::WentOut => "Went out",
        }
    }

    pub fn find(key: &str) -> Option<Self> {
        let mut tabs = Self::TABS.into_iter();
        tabs.find(|group| group.get_key() == key)
    }
}

impl PostList {
    pub fn is_writing(&self) -> bool {
        let mut posts = self.posts.iter();
        posts.any(|row| row.post.is_writing())
    }
}

impl PostCounts {
    pub fn count_all(&self) -> i64 {
        self.ready + self.failed + self.planned + self.went_out
    }

    pub fn count_group(&self, group: PostGroup) -> i64 {
        match group {
            PostGroup::All => self.count_all(),
            PostGroup::Ready => self.ready,
            PostGroup::Planned => self.planned,
            PostGroup::WentOut => self.went_out,
        }
    }
}

#[cfg(test)]
#[path = "post_list_types_tests.rs"]
mod tests;
