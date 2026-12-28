use chrono::NaiveDate;
use kilat_core::domain::error::DomainError;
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

impl CreditLine {
    pub fn get_price(&self, has_cards: bool) -> i64 {
        let cards = if has_cards { self.carousel } else { 0 };
        self.post + cards
    }
}

impl Allowance {
    pub fn count_open_work(&self, rows: &[bool]) -> usize {
        let open = usize::try_from(self.count_open_posts()).unwrap_or_default();
        let Some(line) = &self.credits else {
            return open.min(rows.len());
        };
        let mut left = line.left;
        let fitted = rows.iter().take_while(|has_cards| {
            left -= line.get_price(**has_cards);
            left >= 0
        });
        fitted.count().min(open)
    }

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

impl Allowance {
    pub fn build_full_error(&self) -> DomainError {
        let day = self.opens_on.format("%B %-d");
        DomainError::QuotaExceeded(format!(
            "No posts are left this month. New posts start on {day}."
        ))
    }

    pub fn build_closed_error(&self) -> DomainError {
        let rest = match self.posts_left {
            1 => "Your post stays yours.".to_string(),
            count => format!("Your {count} posts stay yours."),
        };
        DomainError::QuotaExceeded(format!("kilat cannot write new posts now. {rest}"))
    }
}
