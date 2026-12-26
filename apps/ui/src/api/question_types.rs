use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookState {
    Running,
    Found,
    Empty,
    Failed,
    Waiting,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct TopicLook {
    pub word: String,
    pub country: String,
    pub state: LookState,
    pub looked_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct QuestionPlace {
    pub link: String,
    pub title: String,
    pub channel: String,
    pub comments: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct VideoAnswer {
    pub link: String,
    pub channel: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct QuestionPost {
    pub id: String,
    pub created_at: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Question {
    pub id: String,
    pub text: String,
    pub word: String,
    pub country: String,
    pub asks: i64,
    pub places: Vec<QuestionPlace>,
    pub answer: Option<VideoAnswer>,
    pub post: Option<QuestionPost>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct QuestionList {
    pub topics: Vec<TopicLook>,
    pub is_looking: bool,
    pub total: i64,
    pub items: Vec<Question>,
}
