use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, utoipa::ToSchema,
)]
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct OldPlan {
    pub goes_out_at: DateTime<Utc>,
    pub time_zone: String,
    #[serde(default)]
    pub is_half_day: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostedPlace {
    pub place: PostPlace,
    pub posted_at: DateTime<Utc>,
    #[serde(default)]
    pub is_auto: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_plan: Option<OldPlan>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub marked_at: Option<DateTime<Utc>>,
}

impl PostedPlace {
    pub fn new(place: PostPlace, posted_at: DateTime<Utc>) -> Self {
        Self {
            place,
            posted_at,
            is_auto: false,
            link: None,
            from_plan: None,
            marked_at: None,
        }
    }
}

impl PostPlace {
    pub fn find_max_letters(self) -> Option<usize> {
        match self {
            Self::Instagram | Self::Tiktok => Some(2_200),
            Self::Linkedin => Some(3_000),
            Self::X => Some(280),
            Self::Threads => Some(500),
            Self::Facebook | Self::Wordpress => None,
        }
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
