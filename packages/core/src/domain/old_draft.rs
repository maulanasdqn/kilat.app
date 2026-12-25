use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

use super::moved_work::{WorkPart, WorkType};
use super::post_plan::PostPlace;

#[derive(Debug, Clone, Deserialize)]
pub struct OldPost {
    pub channel: String,
    pub is_out: bool,
    pub at: DateTime<Utc>,
    pub planned_by: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OldDraft {
    pub id: Uuid,
    pub kind: WorkType,
    pub title: String,
    pub text: String,
    #[serde(default)]
    pub slides: Vec<WorkPart>,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub posts: Vec<OldPost>,
    #[serde(default)]
    pub is_ai_made: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct OldTurn<'a> {
    pub at: DateTime<Utc>,
    pub posts: Vec<&'a OldPost>,
}

impl OldTurn<'_> {
    fn has_channel(&self, channel: &str) -> bool {
        self.posts.iter().any(|post| post.channel == channel)
    }
}

impl OldPost {
    pub fn find_place(&self) -> Option<PostPlace> {
        match self.channel.as_str() {
            "instagram" => Some(PostPlace::Instagram),
            "facebook" => Some(PostPlace::Facebook),
            "linkedin" => Some(PostPlace::Linkedin),
            "x" => Some(PostPlace::X),
            "threads" => Some(PostPlace::Threads),
            _ => None,
        }
    }
}

impl OldDraft {
    pub fn list_planned(&self) -> Vec<&OldPost> {
        self.posts.iter().filter(|post| !post.is_out).collect()
    }

    pub fn list_turns(&self) -> Vec<OldTurn<'_>> {
        let mut turns: Vec<OldTurn> = Vec::new();
        for post in self.list_planned() {
            let is_free =
                |turn: &&mut OldTurn| turn.at == post.at && !turn.has_channel(&post.channel);
            match turns.iter_mut().find(is_free) {
                Some(turn) => turn.posts.push(post),
                None => turns.push(OldTurn {
                    at: post.at,
                    posts: vec![post],
                }),
            }
        }
        turns.sort_by_key(|turn| turn.at);
        turns
    }

    pub fn has_missing_place(&self) -> bool {
        let mut planned = self.list_planned().into_iter();
        planned.any(|post| post.find_place().is_none())
    }
}
