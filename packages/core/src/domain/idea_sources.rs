use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

use super::brand_profile::format_short_text;
use super::marketing::{Ad, Product};
use super::post::{Post, PostProduct, PostState};
use super::post_check::split_sentences;
use super::post_lesson::find_lesson;
use super::post_result::{PostResult, ResultKind};
use super::post_usual::find_usual;
use super::product_angle::ProductAngle;
use super::week_idea::{IdeaAd, IdeaReason, IdeaSources, WeekIdea, HIDE_DAYS};

const NEW_DAYS: i64 = 14;
const OLD_DAYS: i64 = 60;
const PART: i64 = 100;
const GOOD_PERCENT: i64 = 200;
const LONGEST_LINE: usize = 80;

fn is_used_post(post: &Post) -> bool {
    !post.words.is_empty() || post.state == PostState::Writing
}

fn is_new_day(day: Option<DateTime<Utc>>, now: DateTime<Utc>) -> bool {
    day.is_some_and(|day| day <= now && now - day <= Duration::days(NEW_DAYS))
}

fn is_new_product(product: &Product, now: DateTime<Utc>) -> bool {
    is_new_day(product.details.launched_at, now)
}

impl PostProduct {
    pub fn is_new(&self, now: DateTime<Utc>) -> bool {
        is_new_day(self.launched_at, now)
    }
}

pub fn find_ad_line(ad: &Ad) -> String {
    let (title, body) = (&ad.details.title, ad.details.body.as_deref());
    let brand = ad.details.brand.as_deref().unwrap_or_default();
    let is_name = [format!("{brand} on Google"), format!("{brand} ad")].contains(title);
    let body = body.filter(|body| is_name && !body.trim().is_empty());
    let text = body.unwrap_or(title);
    let sentences = split_sentences(text);
    let first = sentences.first().map(String::as_str).unwrap_or_default();
    format_short_text(first.trim_end_matches('.'), LONGEST_LINE)
}

impl IdeaSources {
    fn list_used(&self) -> impl Iterator<Item = &Post> {
        self.posts.iter().filter(|post| is_used_post(post))
    }

    fn list_unposted(&self) -> impl Iterator<Item = &Product> {
        self.list_by_picture().into_iter().filter(|product| {
            let mut used = self.list_used();
            !used.any(|post| post.product.id == Some(product.id))
        })
    }

    pub(super) fn find_lesson_idea(&self, now: DateTime<Utc>) -> Option<WeekIdea> {
        let lesson = find_lesson(&self.results, now)?;
        let (opening, percent) = (lesson.opening, lesson.percent?);
        let key = format!("lesson:{opening:?}").to_lowercase();
        Some(WeekIdea {
            like_id: Some(lesson.example_id?),
            ..WeekIdea::build(key, IdeaReason::Lesson { opening, percent })
        })
    }

    pub(super) fn list_new_products(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let new = self.list_unposted().filter(|row| is_new_product(row, now));
        let ideas = new.filter_map(|product| {
            let launched_at = product.details.launched_at?;
            let reason = IdeaReason::NewProduct { launched_at };
            Some(WeekIdea::build_product(product, reason))
        });
        ideas.collect()
    }

    pub(super) fn list_ad_ideas(&self) -> Vec<WeekIdea> {
        let is_open = |row: &&IdeaAd| {
            let mut used = self.list_used();
            !used.any(|post| post.ad_id == Some(row.ad.id))
        };
        let build = |row: &IdeaAd| {
            let reason = IdeaReason::Ad {
                brand: row.ad.details.brand.clone(),
                days: row.ad.days_running,
                line: find_ad_line(&row.ad),
                is_saved: row.is_saved,
            };
            WeekIdea {
                ad_id: Some(row.ad.id),
                ..WeekIdea::build(format!("ad:{}", row.ad.id), reason)
            }
        };
        self.ads.iter().filter(is_open).map(build).collect()
    }

    pub(super) fn list_quiet_products(&self, now: DateTime<Utc>) -> Vec<WeekIdea> {
        let quiet = self.list_unposted().filter(|row| !is_new_product(row, now));
        let ideas = quiet.map(|product| {
            let place = product.details.sales_rank;
            let angle = ProductAngle::Reason;
            WeekIdea::build_product(product, IdeaReason::QuietProduct { place, angle })
        });
        ideas.collect()
    }

    pub(super) fn find_subject_idea(&self, now: DateTime<Utc>) -> Option<WeekIdea> {
        let subject = self.subject.as_ref()?;
        let since = now - Duration::days(HIDE_DAYS);
        let is_same = |post: &Post| {
            let is_free = post.ad_id.is_none() && post.like_id.is_none();
            is_free && post.created_at > since
        };
        if !self.products.is_empty() || self.list_used().any(is_same) {
            return None;
        }
        let line = format_short_text(&subject.title, LONGEST_LINE);
        let reason = IdeaReason::Subject { line };
        Some(WeekIdea::build("subject".to_string(), reason))
    }

    fn build_best_post(&self, row: &PostResult) -> Option<WeekIdea> {
        let views = row.find_count(ResultKind::Views)?;
        let usual = find_usual(&self.results, row).views?;
        let percent = (views * PART).checked_div(usual)?;
        let post = &row.post;
        let is_again = self.list_used().any(|other| other.like_id == Some(post.id));
        if percent < GOOD_PERCENT || is_again || post.words.is_empty() {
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
