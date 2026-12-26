use serde::Deserialize;
use serde::Serialize;

use crate::api::post_types::Post;
use crate::api::yes_calls::PlanYes;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PostPlace {
    Instagram,
    Facebook,
    Tiktok,
    Linkedin,
    X,
    Threads,
    Wordpress,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostPlan {
    pub places: Vec<PostPlace>,
    #[serde(default)]
    pub auto_places: Vec<PostPlace>,
    #[serde(default)]
    pub yes: Option<PlanYes>,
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
    #[serde(default)]
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PostedTurn {
    pub place: PostPlace,
    pub posted_at: String,
    pub local: PlanTime,
    pub is_auto: bool,
    pub link: Option<String>,
    #[serde(default)]
    pub turn: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PostedDay {
    Today,
    Yesterday,
    On { date: String },
    NotYet,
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
    pub day: String,
    pub time: Option<String>,
    pub posted_at: String,
    #[serde(default)]
    pub is_auto: bool,
    #[serde(default)]
    pub link: Option<String>,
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
    pub missed: Vec<Post>,
    #[serde(default)]
    pub asked: usize,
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

impl PostPlan {
    pub fn list_hand_places(&self) -> Vec<PostPlace> {
        let mut places = self.places.clone();
        places.retain(|place| !self.auto_places.contains(place));
        places
    }
}

impl PostPlace {
    pub const ALL: [Self; 7] = [
        Self::Instagram,
        Self::Facebook,
        Self::Tiktok,
        Self::Linkedin,
        Self::X,
        Self::Threads,
        Self::Wordpress,
    ];

    pub fn list_open(has_blog: bool, chosen: &[Self]) -> Vec<Self> {
        let is_open =
            |place: &Self| *place != Self::Wordpress || has_blog || chosen.contains(place);
        Self::ALL.into_iter().filter(is_open).collect()
    }

    pub fn find_max_letters(self) -> Option<usize> {
        match self {
            Self::Instagram | Self::Tiktok => Some(2_200),
            Self::Linkedin => Some(3_000),
            Self::X => Some(280),
            Self::Threads => Some(500),
            Self::Facebook | Self::Wordpress => None,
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
            Self::Wordpress => "WordPress",
        }
    }
}
