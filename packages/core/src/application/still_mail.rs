use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::post_mail::Letter;
use crate::domain::mail_page::{MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::media::PictureSize;
use crate::domain::post::Post;
use crate::domain::post_plan::{format_on_day, PostPlan};

const MAX_PICTURES: usize = 4;
const LATE_PAGE: &str = "/publish/late";

struct StillWords {
    title: String,
    text: String,
    button: String,
    note: &'static str,
    end: &'static str,
}

fn build_words(count: usize, start: &str) -> StillWords {
    if count == 1 {
        return StillWords {
            title: "Your post still waits".to_string(),
            text: format!("It is finished. kilat found a new day for it, {start}"),
            button: "Plan it again".to_string(),
            note: "You see the new day first, and you can change it",
            end: "You get this email one time for this post",
        };
    }
    let all = match count {
        2 => "both".to_string(),
        count => format!("all {count}"),
    };
    StillWords {
        title: format!("Your {count} posts still wait"),
        text: format!("They are finished. kilat found new days for all of them, from {start}"),
        button: format!("Plan {all} again"),
        note: "You see the new days first, and you can change each one",
        end: "You get this email one time for these posts",
    }
}

fn format_start(plan: &PostPlan, now: DateTime<Utc>, is_one: bool) -> String {
    let day = plan.build_local(now).day;
    let day = if is_one { format_on_day(&day) } else { day };
    format!("{day} at {}", plan.format_clock())
}

impl Letter {
    pub fn build_still_mail(
        &self,
        workspace_id: Uuid,
        found: &[(Post, DateTime<Utc>)],
        now: DateTime<Utc>,
    ) -> Option<Mail> {
        let (first, goes_out_at) = found.first()?;
        let plan = PostPlan {
            goes_out_at: *goes_out_at,
            ..first.plan.clone()?
        };
        let start = format_start(&plan, now, found.len() == 1);
        let words = build_words(found.len(), &start);
        let pictures = found
            .iter()
            .filter_map(|(post, _)| self.find_picture(post, PictureSize::Square));
        let pictures: Vec<String> = pictures.take(MAX_PICTURES).collect();
        let pictures = (!pictures.is_empty()).then_some(MailPart::Pictures(pictures));
        let button = self.build_brand_link(workspace_id, (&words.button, LATE_PAGE));
        let page = MailPage::default()
            .add_parts(pictures)
            .add_part(MailPart::Title(words.title.clone()))
            .add_part(MailPart::Text(words.text))
            .add_part(MailPart::Button(button))
            .add_part(MailPart::Note(words.note.to_string()))
            .add_part(MailPart::End(words.end.to_string()));
        let subject = words.title.replacen('Y', "y", 1);
        Some(self.build_mail(&subject, page))
    }
}

#[cfg(test)]
#[path = "still_mail_tests.rs"]
mod tests;
