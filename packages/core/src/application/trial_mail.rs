use chrono::{DateTime, Duration, Utc};
use chrono_tz::Tz;

use super::post_mail::Letter;
use crate::domain::credit::CreditPeriod;
use crate::domain::mail_port::Mail;
use crate::domain::plan_offer::{format_money, PlanOffer};

pub const FIRST_HOURS: i64 = 88;
pub const LAST_HOURS: i64 = 24;
const FREE_HOURS: i64 = 64;

pub struct TrialLetter<'a> {
    pub letter: &'a Letter,
    pub zone: Tz,
    pub posts: usize,
    pub offer: &'a PlanOffer,
    pub currency: &'a str,
    pub post_credits: i64,
}

fn format_posts(count: usize) -> String {
    if count == 1 {
        return "1 post".to_string();
    }
    format!("{count} posts")
}

impl TrialLetter<'_> {
    fn write_price(&self, ends_at: DateTime<Utc>, now: DateTime<Utc>) -> String {
        let price = format_money(self.offer.cents, self.currency);
        let posts = self.offer.credits / self.post_credits.max(1);
        let line = format!("Starter costs {price} a month. That is about {posts} posts a month.");
        if ends_at - now < Duration::hours(FREE_HOURS) {
            return line;
        }
        let day = ends_at.with_timezone(&self.zone).format("%A");
        format!("{line} If you start it today, the first bill comes on {day}.")
    }

    fn write_links(&self) -> String {
        let site = self.letter.site_url.trim_end_matches('/');
        if self.posts == 0 {
            return format!("Write your first post:\n{site}/create\n\n");
        }
        let posts = format_posts(self.posts);
        format!(
            "Keep my posts coming:\n{site}/settings/credits/plans\n\n\
             See my {posts}:\n{site}/create\n\n"
        )
    }

    pub fn build_mail(&self, period: &CreditPeriod, now: DateTime<Utc>) -> Mail {
        let end = period.ends_at.with_timezone(&self.zone);
        let (day, date) = (end.format("%A"), end.format("%A, %B %-d"));
        let title = match self.posts {
            0 => format!("Your trial ends on {day}."),
            count => format!("You made {} with kilat.", format_posts(count)),
        };
        let rest = match self.posts {
            0 => String::new(),
            1 => format!("After {day}, you can still read and download your post.\n\n"),
            _ => format!("After {day}, you can still read and download your posts.\n\n"),
        };
        let text = format!(
            "{title}\n\nYour free trial goes on until {date}. You gave us no card, so you pay \
             nothing if you stop here.\n\n{}\n\n{}{rest}",
            self.write_price(period.ends_at, now),
            self.write_links()
        );
        let subject = format!("your trial ends on {day}");
        self.letter.build_mail(&subject, &text)
    }
}

#[cfg(test)]
#[path = "trial_mail_tests.rs"]
mod tests;
