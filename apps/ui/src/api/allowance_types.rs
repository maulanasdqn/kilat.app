use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Allowance {
    pub posts_left: i64,
    pub monthly_posts: i64,
    pub opens_on: String,
    #[serde(default)]
    pub is_closed: bool,
    #[serde(default)]
    pub has_articles: bool,
    #[serde(default)]
    pub credits: Option<CreditLine>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CreditLine {
    pub post: i64,
    #[serde(default)]
    pub carousel: i64,
    #[serde(default)]
    pub article: i64,
    pub left: i64,
    #[serde(default)]
    pub can_pay: bool,
    #[serde(default)]
    pub stop: Option<WriteStop>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WriteStop {
    TrialOver,
    PlanOver,
    Credits,
    Email,
}
