use chrono::NaiveDate;
use serde::Serialize;

use super::write_stop::WriteStop;

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Allowance {
    pub posts_left: i64,
    pub monthly_posts: i64,
    pub opens_on: NaiveDate,
    pub is_closed: bool,
    pub has_articles: bool,
    pub credits: Option<CreditLine>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CreditLine {
    pub post: i64,
    pub carousel: i64,
    pub article: i64,
    pub left: i64,
    pub can_pay: bool,
    pub stop: Option<WriteStop>,
    pub free_posts: Option<i64>,
}

impl Allowance {
    pub fn count_open_posts(&self) -> i64 {
        let credits = self.credits.as_ref();
        if self.is_closed || credits.is_some_and(|line| line.stop.is_some()) {
            return 0;
        }
        let free_posts = credits.and_then(|line| line.free_posts);
        free_posts.map_or(self.posts_left, |count| count.min(self.posts_left))
    }

    pub fn needs_email(&self) -> bool {
        let free_posts = self.credits.as_ref().and_then(|line| line.free_posts);
        free_posts.is_some_and(|count| count < self.posts_left)
    }
}
