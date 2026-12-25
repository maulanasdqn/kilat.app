use serde::Deserialize;
use serde::Serialize;

use crate::api::post_types::Post;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostPlace {
    Instagram,
    Facebook,
    Tiktok,
    Linkedin,
    X,
    Threads,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostPlan {
    pub places: Vec<PostPlace>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PlanTime {
    pub date: String,
    pub day: String,
    pub time: String,
    pub zone_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostedPlace {
    pub place: PostPlace,
    #[serde(default)]
    pub posted_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum NewTime {
    Hour,
    Tomorrow,
    At { date: String, time: String },
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PostedRow {
    pub place: PostPlace,
    pub time: String,
    pub post: Post,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PlanDay {
    pub date: String,
    pub weekday: String,
    pub planned: Vec<Post>,
    pub posted: Vec<PostedRow>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PostWeek {
    pub today: String,
    pub time_zone: String,
    pub zone_name: String,
    pub due: Vec<Post>,
    #[serde(default)]
    pub ready: Vec<Post>,
    pub days: Vec<PlanDay>,
    pub last_places: Vec<PostPlace>,
    pub is_first: bool,
    pub can_remind: bool,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct PostReview {
    pub posts: Vec<Post>,
    pub places: Vec<PostPlace>,
    pub time: PlanTime,
}

impl PostPlace {
    pub const ALL: [Self; 6] = [
        Self::Instagram,
        Self::Facebook,
        Self::Tiktok,
        Self::Linkedin,
        Self::X,
        Self::Threads,
    ];

    pub fn find_max_letters(self) -> Option<usize> {
        match self {
            Self::Instagram | Self::Tiktok => Some(2_200),
            Self::Linkedin => Some(3_000),
            Self::X => Some(280),
            Self::Threads => Some(500),
            Self::Facebook => None,
        }
    }

    pub fn get_key(self) -> String {
        self.get_name().to_lowercase()
    }

    pub fn get_name(self) -> &'static str {
        match self {
            Self::Instagram => "Instagram",
            Self::Facebook => "Facebook",
            Self::Tiktok => "TikTok",
            Self::Linkedin => "LinkedIn",
            Self::X => "X",
            Self::Threads => "Threads",
        }
    }
}
