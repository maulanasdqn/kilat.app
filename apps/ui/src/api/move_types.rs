use serde::Deserialize;

use crate::api::post_types::Post;

pub const MOVE_PATH: &str = "/move";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct MoveNumbers {
    pub credits: i64,
    pub drafts: i64,
    pub files: i64,
    pub planned_posts: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct MoveView {
    pub before: MoveNumbers,
    pub after: MoveNumbers,
    pub undated_drafts: i64,
    #[serde(default)]
    pub undated_draft: Option<String>,
    pub has_new_way: bool,
    pub has_bill: bool,
    pub next_post: Option<Post>,
    pub support_email: Option<String>,
}
