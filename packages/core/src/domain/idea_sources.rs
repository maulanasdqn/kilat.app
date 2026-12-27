use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::brand_profile::format_short_text;
use super::post::{Post, PostState};
use super::post_lesson::find_lesson;
use super::post_result::{PostResult, ResultKind};
use super::post_usual::find_usual;
use super::week_idea::{IdeaReason, IdeaSources, WeekIdea, CAROUSEL_KEY, HIDE_DAYS};

const OLD_DAYS: i64 = 60;
const PART: i64 = 100;
const GOOD_PERCENT: i64 = 200;
pub(super) const LONGEST_LINE: usize = 80;

fn is_used_post(post: &Post) -> bool {
    !post.words.is_empty() || post.state == PostState::Writing
}

impl IdeaSources {
    pub(super) fn list_used(&self) -> impl Iterator<Item = &Post> {
        self.posts.iter().filter(|post| is_used_post(post))
    }

    pub(super) fn find_lesson_idea(&self, now: DateTime<Utc>) -> Option<WeekIdea> {
        let lesson = find_lesson(&self.results, now)?;
        let (opening, percent) = (lesson.opening, lesson.percent?);
        let example_id = lesson.example_id?;
        let since = now - Duration::days(HIDE_DAYS);
        let is_same = |post: &Post| post.like_id == Some(example_id) && post.created_at > since;
        if self.list_used().any(is_same) {
            return None;
        }
        let is_carousel = lesson.is_carousel;
        let key = if is_carousel {
            CAROUSEL_KEY.to_string()
        } else {
            format!("lesson:{opening:?}").to_lowercase()
        };
        let reason = IdeaReason::Lesson {
            opening,
            percent,
            is_carousel,
        };
        Some(WeekIdea {
            like_id: Some(example_id),
            ..WeekIdea::build(key, reason)
        })
    }

    fn build_best_post(&self, row: &PostResult) -> Option<WeekIdea> {
        let views = row.find_count(ResultKind::Views)?;
        let usual = find_usual(&self.results, row).views?;
        let percent = (views * PART).checked_div(usual)?;
        let post = &row.post;
        let is_again = self.list_used().any(|other| other.like_id == Some(post.id));
        let is_text = post.words.is_empty() || post.article.is_some();
        if percent < GOOD_PERCENT || is_again || is_text {
            return None;
        }
        let reason = IdeaReason::BestPost {
            percent,
            posted_at: row.posted.posted_at,
            line: format_short_text(&post.words.first_line, LONGEST_LINE),
        };
        let known = |id: &Uuid| self.products.iter().any(|product| product.id == *id);
        Some(WeekIdea {
            like_id: Some(post.id),
            product_id: post.product.id.filter(known),
            ..WeekIdea::build(format!("post:{}", post.id), reason)
        })
    }

    pub(super) fn list_best_posts(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let until = now - Duration::days(OLD_DAYS);
        let old = self.results.iter();
        let old = old.filter(|row| row.posted.posted_at <= until);
        let ideas = old.filter_map(|row| self.build_best_post(row));
        let mut ideas: Vec<WeekIdea> = ideas.collect();
        ideas.sort_by_key(|idea| match idea.reason {
            IdeaReason::BestPost { percent, .. } => -percent,
            _ => 0,
        });
        ideas
    }
}
