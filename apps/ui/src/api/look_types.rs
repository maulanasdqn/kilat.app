use serde::Deserialize;
use serde::Serialize;

use crate::api::brand_types::Country;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchState {
    Running,
    Found,
    Empty,
    Waiting,
    Failed,
    Closed,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SourceLook {
    pub source: String,
    pub state: SearchState,
    pub ad_count: i64,
    pub next_try_at: Option<String>,
    pub has_next_day: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WordCount {
    pub word: String,
    pub ad_count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WordLook {
    pub word: String,
    pub countries: Vec<Country>,
    pub ad_count: i64,
    pub sources: Vec<SourceLook>,
    pub wider: Vec<WordCount>,
}

#[derive(Serialize)]
pub struct WordRequest {
    pub word: String,
    pub country: String,
}
