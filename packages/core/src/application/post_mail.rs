use chrono::{DateTime, Utc};

use crate::domain::brand_profile::format_short_text;
use crate::domain::mail_page::{MailLink, MailPage, MailPart, MailRow};
use crate::domain::mail_port::Mail;
use crate::domain::media::{build_picture_link, PictureSize};
use crate::domain::post::Post;
use crate::domain::post_calendar::join_place_names;
use crate::domain::post_plan::PostPlan;
use crate::domain::post_waiting::{PostTask, WaitingPost};

const MAX_ROWS: usize = 10;
const LONGEST_WORDS: usize = 200;
const OTHER_TIME: &str = "Choose a different time";
const SAFE_POST: &str = "Your post is safe. Nobody saw half a post.";
const DAILY_END: &str =
    "You get this email once a day at most, and only when something new needs you";

#[derive(Debug, Clone)]
pub struct Letter {
    pub to: String,
    pub brand: String,
    pub site_url: String,
    pub stop_page: String,
    pub stop_call: String,
}

fn format_short_words(text: &str) -> String {
    let short = format_short_text(text, LONGEST_WORDS);
    let is_whole = text.split_whitespace().count() == short.split_whitespace().count();
    if is_whole {
        return short;
    }
    format!("{}…", short.trim_end_matches('.'))
}

fn format_place_names(post: &Post) -> String {
    let places = post
        .plan
        .as_ref()
        .map(|plan| join_place_names(&plan.list_hand_places()));
    places.unwrap_or_default()
}

fn format_plan(post: &Post, now: DateTime<Utc>) -> Option<String> {
    let plan = post.plan.as_ref()?;
    let (day, time) = (plan.build_local(now).day, plan.format_clock());
    if plan.goes_out_at <= now {
        return Some(format!("The time was {day} at {time}"));
    }
    Some(format!("Planned for {day} at {time}"))
}

fn format_planned_time(plan: &PostPlan, now: DateTime<Utc>) -> String {
    let (local, clock) = (plan.build_local(now), plan.format_clock());
    let (day, zone) = (local.day, local.zone_name);
    format!("You planned this post for {day} at {clock}, {zone} time")
}

fn format_check(post: &Post) -> String {
    match post.claims.len() {
        0 => "Your video needs a check first".to_string(),
        1 => "One sentence needs a check first".to_string(),
        count => format!("{count} sentences need a check first"),
    }
}

fn format_task(row: &WaitingPost, now: DateTime<Utc>) -> String {
    let post = &row.post;
    let detail = match row.task {
        PostTask::Stopped => return "WordPress did not take it. Your post is safe".to_string(),
        PostTask::Send | PostTask::Today => {
            format!("Post it on {}", format_place_names(post))
        }
        PostTask::Check => format_check(post),
        PostTask::Write => return "kilat could not write it. Your choice is saved".to_string(),
        PostTask::Plan => return "Finished, but it has no time yet".to_string(),
    };
    let plan = format_plan(post, now).map(|plan| format!("{plan}. {detail}"));
    plan.unwrap_or(detail)
}

fn format_action(row: &WaitingPost) -> String {
    match (row.task, row.post.claims.len()) {
        (PostTask::Stopped, _) => "See why".to_string(),
        (PostTask::Send, _) => "Post it from my phone".to_string(),
        (PostTask::Today, _) => "See the picture and the words".to_string(),
        (PostTask::Write, _) => "Try again".to_string(),
        (PostTask::Plan, _) => "Plan it".to_string(),
        (PostTask::Check, 0) => "Check my video".to_string(),
        (PostTask::Check, 1) => "Check one sentence".to_string(),
        (PostTask::Check, count) => format!("Check {count} sentences"),
    }
}

fn format_count(count: usize) -> String {
    match count {
        1 => "1 post needs you".to_string(),
        count => format!("{count} posts need you"),
    }
}

fn format_rest(count: usize) -> Option<MailPart> {
    let text = match count {
        0 => return None,
        1 => "And 1 more post".to_string(),
        count => format!("And {count} more posts"),
    };
    Some(MailPart::Text(text))
}

pub(super) fn build_subject(brand: &str, text: &str) -> String {
    if brand.is_empty() {
        let mut letters = text.chars();
        let first = letters.next().map(char::to_uppercase);
        return first.into_iter().flatten().chain(letters).collect();
    }
    format!("{brand}: {text}")
}

impl Letter {
    pub(super) fn build_mail(&self, subject: &str, page: MailPage) -> Mail {
        let page = page.add_part(MailPart::Stop(self.stop_page.clone()));
        let mail = page.build_mail(&self.to, &build_subject(&self.brand, subject));
        Mail {
            stop_link: Some(self.stop_call.clone()),
            ..mail
        }
    }

    fn find_picture(&self, post: &Post, size: PictureSize) -> Option<String> {
        build_picture_link(&self.site_url, post.product.image_key.as_deref(), size)
    }

    fn build_row(&self, row: &WaitingPost, now: DateTime<Utc>) -> MailRow {
        let link = format!("{}{}", self.site_url, row.build_path());
        MailRow {
            picture: self.find_picture(&row.post, PictureSize::Square),
            title: row.post.format_short_title(),
            text: format_task(row, now),
            action: MailLink::new(format_action(row), link),
        }
    }

    pub fn build_due_mail(&self, post: &Post, now: DateTime<Utc>) -> Option<Mail> {
        let plan = post.plan.as_ref()?;
        let task = if post.has_open_claim() {
            PostTask::Check
        } else {
            PostTask::Send
        };
        let post = post.clone();
        let row = WaitingPost { task, post };
        let post = &row.post;
        let text = match task {
            PostTask::Check => format_check(post),
            _ => format_short_words(&post.words.text),
        };
        let time_link = format!("{}/publish/{}/planned", self.site_url, post.id);
        let picture = self.find_picture(post, PictureSize::Small);
        let page = MailPage::default()
            .add_parts(picture.map(MailPart::Picture))
            .add_part(MailPart::Title(post.format_short_title()))
            .add_parts((!text.is_empty()).then_some(MailPart::Text(text)))
            .add_part(MailPart::Button(self.build_row(&row, now).action))
            .add_part(MailPart::Second(MailLink::new(OTHER_TIME, time_link)))
            .add_part(MailPart::End(format_planned_time(plan, now)));
        let hand_places = plan.list_hand_places();
        let places = if hand_places.is_empty() {
            &plan.places
        } else {
            &hand_places
        };
        let places = join_place_names(places);
        let subject = format!("time to post {} on {places}", post.format_name());
        Some(self.build_mail(&subject, page))
    }

    pub fn build_stopped_mail(&self, post: &Post, now: DateTime<Utc>) -> Option<Mail> {
        let problem = post.find_send_problem()?;
        let plan = post.plan.as_ref()?;
        let post_link = format!("{}/publish/{}", self.site_url, post.id);
        let time_link = format!("{post_link}/planned");
        let picture = self.find_picture(post, PictureSize::Small);
        let page = MailPage::default()
            .add_parts(picture.map(MailPart::Picture))
            .add_part(MailPart::Title(post.format_short_title()))
            .add_part(MailPart::Text(problem.format_reason().to_string()))
            .add_part(MailPart::Text(SAFE_POST.to_string()))
            .add_part(MailPart::Button(MailLink::new("See the post", post_link)))
            .add_part(MailPart::Second(MailLink::new(OTHER_TIME, time_link)))
            .add_part(MailPart::End(format_planned_time(plan, now)));
        let subject = format!("{} did not go out to WordPress", post.format_name());
        Some(self.build_mail(&subject, page))
    }

    pub fn build_daily_mail(&self, rows: &[WaitingPost], now: DateTime<Utc>) -> Option<Mail> {
        let (first, others) = rows.split_first()?;
        let name = first.post.format_name();
        let subject = match others.len() {
            0 => format!("{name} needs you"),
            1 => format!("{name} and 1 more post need you"),
            count => format!("{name} and {count} more posts need you"),
        };
        let others = others.iter().take(MAX_ROWS - 1);
        let page = MailPage::default()
            .add_part(MailPart::Title(format_count(rows.len())))
            .add_part(MailPart::FirstRow(self.build_row(first, now)))
            .add_parts(others.map(|row| MailPart::Row(self.build_row(row, now))))
            .add_parts(format_rest(rows.len().saturating_sub(MAX_ROWS)))
            .add_part(MailPart::End(DAILY_END.to_string()));
        Some(self.build_mail(&subject, page))
    }
}

#[cfg(test)]
#[path = "post_mail_tests.rs"]
mod tests;
