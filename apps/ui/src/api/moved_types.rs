use serde::Deserialize;

use crate::api::plan_types::PostPlace;
use crate::api::post_types::Post;

const CLIP_NAME: &str = "clip.mp4";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkPart {
    pub title: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkFile {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct MovedWork {
    pub kind: WorkType,
    pub parts: Vec<WorkPart>,
    pub files: Vec<WorkFile>,
    pub is_fixed: bool,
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

    pub fn get_part_title(self) -> &'static str {
        match self {
            Self::Carousel => "On each picture",
            Self::ShortVideo | Self::LongVideo => "In each scene",
            _ => "Your parts",
        }
    }
}

impl WorkPart {
    pub fn build_text(&self) -> String {
        let parts = [self.title.trim(), self.text.trim()];
        let parts: Vec<&str> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        parts.join("\n\n")
    }
}

impl WorkFile {
    pub fn is_clip(&self) -> bool {
        self.name == CLIP_NAME
    }
}

pub fn build_work_path(id: &str, place: usize) -> String {
    format!("/api/v1/posts/{id}/files/{place}")
}

impl Post {
    pub fn is_fixed(&self) -> bool {
        self.moved.as_ref().is_some_and(|work| work.is_fixed)
    }

    pub fn is_thread(&self) -> bool {
        let is_thread = |work: &MovedWork| work.kind == WorkType::X && !work.parts.is_empty();
        self.moved.as_ref().is_some_and(is_thread)
    }

    pub fn can_plan(&self) -> bool {
        let kind = self.moved.as_ref().map(|work| work.kind);
        !matches!(kind, Some(WorkType::Blog | WorkType::LongVideo))
    }

    pub fn list_work_files(&self) -> &[WorkFile] {
        self.moved.as_ref().map_or(&[], |work| &work.files)
    }

    pub fn has_more_files(&self) -> bool {
        let files = self.list_work_files();
        files.len() > 1 || files.iter().any(WorkFile::is_clip)
    }

    pub fn build_sent_text(&self) -> String {
        let work = self.moved.as_ref().filter(|_| self.is_thread());
        let first = work.and_then(|work| work.parts.first());
        first.map_or_else(|| self.words.build_text(), WorkPart::build_text)
    }

    pub fn count_letters(&self, place: PostPlace) -> usize {
        let work = self
            .moved
            .as_ref()
            .filter(|_| self.is_thread() && place == PostPlace::X);
        let texts = work.map(|work| work.parts.iter().map(WorkPart::build_text).collect());
        let texts: Vec<String> = texts.unwrap_or_else(|| vec![self.build_place_text(place)]);
        let counts = texts.iter().map(|text| text.chars().count());
        counts.max().unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "moved_types_tests.rs"]
mod tests;
