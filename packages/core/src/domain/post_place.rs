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
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostedPlace {
    pub place: PostPlace,
    pub posted_at: DateTime<Utc>,
}

impl PostPlace {
    pub fn find_max_letters(self) -> Option<usize> {
        match self {
            Self::Instagram | Self::Tiktok => Some(2_200),
            Self::Linkedin => Some(3_000),
            Self::X => Some(280),
            Self::Threads => Some(500),
            Self::Facebook => None,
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
        }
    }
}
