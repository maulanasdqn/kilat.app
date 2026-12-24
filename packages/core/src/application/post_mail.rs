use chrono::{DateTime, Utc};

use crate::domain::mail_port::Mail;
use crate::domain::post::Post;
use crate::domain::post_calendar::join_place_names;
use crate::domain::post_plan::PostPlan;
use crate::domain::post_waiting::{PostTask, WaitingPost};

const MAX_ROWS: usize = 10;

#[derive(Debug, Clone)]
pub struct Letter {
    pub to: String,
    pub brand: String,
    pub site_url: String,
    pub stop_page: String,
    pub stop_call: String,
}

fn format_place_names(post: &Post) -> String {
    let places = post
        .plan
        .as_ref()
        .map(|plan| join_place_names(&plan.places));
    places.unwrap_or_default()
}

fn format_check(post: &Post, now: DateTime<Utc>) -> String {
    let count = match post.claims.len() {
        0 => "Your video needs".to_string(),
        1 => "One sentence needs".to_string(),
        count => format!("{count} sentences need"),
    };
    let plan = post.plan.as_ref().filter(|plan| plan.goes_out_at > now);
    let Some(plan) = plan else {
        return format!("{count} you before you can post it.");
    };
    let (day, time) = (plan.build_local(now).day, plan.format_clock());
    format!("{count} you. The plan is {day} at {time}.")
}

fn format_task(row: &WaitingPost, now: DateTime<Utc>) -> String {
    let post = &row.post;
    match row.task {
        PostTask::Send => format!("It is time to post it on {}.", format_place_names(post)),
        PostTask::Today => {
            let time = post.plan.as_ref().map(PostPlan::format_clock);
            let places = format_place_names(post);
            format!("Post it on {places} today at {}.", time.unwrap_or_default())
        }
        PostTask::Check => format_check(post, now),
        PostTask::Write => "kilat could not write it. Open it and try again.".to_string(),
        PostTask::Plan => "It is ready. Choose when it goes out.".to_string(),
    }
}

fn format_rest(count: usize) -> String {
    match count {
        0 => String::new(),
        1 => "And 1 more post.\n\n".to_string(),
        count => format!("And {count} more posts.\n\n"),
    }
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
    pub(super) fn build_mail(&self, subject: &str, text: &str) -> Mail {
        Mail {
            to: self.to.clone(),
            subject: build_subject(&self.brand, subject),
            text: format!("{text}Stop this email: {}\n", self.stop_page),
            stop_link: Some(self.stop_call.clone()),
        }
    }

    pub fn build_due_mail(&self, post: &Post, now: DateTime<Utc>) -> Option<Mail> {
        let plan = post.plan.as_ref()?;
        let places = join_place_names(&plan.places);
        let action = if !post.has_open_claim() {
            "Open this link on your phone. It has your picture and your words:"
        } else if post.claims.is_empty() {
            "Your video needs you first. Open this link:"
        } else {
            "A sentence in this post needs you first. Open this link:"
        };
        let text = format!(
            "It is {} in {}.\n\n{}\n\n{action}\n{}/publish/{}\n\n",
            plan.format_clock(),
            plan.build_local(now).zone_name,
            post.words.first_line,
            self.site_url,
            post.id,
        );
        let subject = format!("time to post {} on {places}", post.format_name());
        Some(self.build_mail(&subject, &text))
    }

    pub fn build_daily_mail(&self, rows: &[WaitingPost], now: DateTime<Utc>) -> Option<Mail> {
        let (first, others) = rows.split_first()?;
        let name = first.post.format_name();
        let subject = match others.len() {
            0 => format!("{name} needs you"),
            1 => format!("{name} and 1 more post need you"),
            count => format!("{name} and {count} more posts need you"),
        };
        let mut text = String::new();
        for row in rows.iter().take(MAX_ROWS) {
            let (task, path) = (format_task(row, now), row.build_path());
            let name = row.post.format_name();
            text = format!("{text}{name}\n{task}\n{}{path}\n\n", self.site_url);
        }
        let rest = format_rest(rows.len().saturating_sub(MAX_ROWS));
        let end = "You get this email once a day at most, and only when something new needs you.";
        Some(self.build_mail(&subject, &format!("{text}{rest}{end}\n")))
    }
}

#[cfg(test)]
#[path = "post_mail_tests.rs"]
mod tests;
