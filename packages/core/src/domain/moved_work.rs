use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::error::DomainError;
use super::post::{Post, PostWords};
use super::post_check::list_sentences;
use super::post_plan::PostPlace;

pub const CLIP_NAME: &str = "clip.mp4";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WorkType {
    Linkedin,
    X,
    Threads,
    Facebook,
    Blog,
    Carousel,
    ShortVideo,
    LongVideo,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct WorkPart {
    pub title: String,
    #[serde(alias = "body")]
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct WorkFile {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct MovedWork {
    pub kind: WorkType,
    #[serde(default)]
    pub parts: Vec<WorkPart>,
    #[serde(default)]
    pub files: Vec<WorkFile>,
    #[serde(default)]
    pub is_fixed: bool,
    #[serde(default)]
    pub copy_of: Option<Uuid>,
}

impl WorkType {
    pub fn get_name(self) -> &'static str {
        match self {
            Self::Linkedin => "LinkedIn post",
            Self::X => "X post",
            Self::Threads => "Threads post",
            Self::Facebook => "Facebook post",
            Self::Blog => "Blog post",
            Self::Carousel => "Carousel",
            Self::ShortVideo => "Short video",
            Self::LongVideo => "Long video",
        }
    }

    pub fn is_video(self) -> bool {
        matches!(self, Self::ShortVideo | Self::LongVideo)
    }

    pub fn find_place(self) -> Option<PostPlace> {
        match self {
            Self::Linkedin => Some(PostPlace::Linkedin),
            Self::X => Some(PostPlace::X),
            Self::Threads => Some(PostPlace::Threads),
            Self::Facebook => Some(PostPlace::Facebook),
            Self::Blog | Self::Carousel | Self::ShortVideo | Self::LongVideo => None,
        }
    }
}

impl WorkFile {
    pub fn is_picture(&self) -> bool {
        self.name != CLIP_NAME
    }
}

impl Post {
    pub fn build_words(&self, words: &PostWords) -> Result<PostWords, DomainError> {
        if self.moved.is_some() {
            return words.build_moved();
        }
        if let Some(work) = &self.article {
            return words.build_article(work);
        }
        words.build_clean()
    }

    pub fn is_fixed(&self) -> bool {
        self.moved.as_ref().is_some_and(|work| work.is_fixed)
    }

    pub fn list_moved_sentences(&self) -> Vec<String> {
        if self.moved.is_none() {
            return Vec::new();
        }
        let before = self.before.iter().map(|version| &version.words);
        let words = before.chain([&self.words]);
        words.flat_map(list_sentences).collect()
    }

    pub fn get_title(&self) -> &str {
        let first = Some(&self.words.first_line);
        let names = [first, self.theme.as_ref(), self.idea.as_ref()];
        let mut names = names.into_iter().flatten();
        let found = names.find(|name| !name.trim().is_empty());
        found.unwrap_or(&self.product.title)
    }
}
