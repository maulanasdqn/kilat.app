use chrono::DateTime;
use chrono_tz::Tz;

use super::empty_week_mail::{FOLLOW, SEE_BILL};
use super::post_mail::build_subject;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::weekly_posts::{FewReason, WeeklyEnd};

const WHY_LINE: &str = "You get this email because you wrote your week and closed kilat";
const WEEKLY_LINE: &str = "You get this email because kilat makes your posts each week. \
    You can stop it on the page Publish";

const CREDITS: &str = "Get more credits";

pub struct CreditNews {
    pub count: usize,
    pub opens_at: Option<DateTime<Tz>>,
    pub has_open_bill: bool,
    pub owner: Option<String>,
    pub link: Option<String>,
}

pub struct BatchLetter {
    pub to: String,
    pub brand: String,
    pub link: String,
    pub follow_link: Option<String>,
    pub first_line: Option<String>,
    pub picture: Option<String>,
    pub ready: usize,
    pub count: usize,
    pub weekly: Option<WeeklyEnd>,
    pub credits: Option<CreditNews>,
}

fn format_few_line(end: WeeklyEnd) -> Option<String> {
    let WeeklyEnd { made, wanted, .. } = end;
    Some(match end.reason? {
        FewReason::Waiting => {
            "Posts from before still wait for you, so kilat made fewer new ones".to_string()
        }
        FewReason::Ideas if made == 1 => {
            format!("kilat found 1 good idea this week, not {wanted}")
        }
        FewReason::Ideas | FewReason::Picture => {
            format!("kilat found {made} good ideas this week, not {wanted}")
        }
        FewReason::Credits | FewReason::TrialOver | FewReason::PlanOver => {
            format!("You had credits for {made} this week, not {wanted}")
        }
    })
}

impl CreditNews {
    fn format_title(&self) -> String {
        match self.count {
            1 => "1 post waits for credits".to_string(),
            count => format!("{count} posts wait for credits"),
        }
    }

    fn format_next(&self) -> Option<String> {
        if self.has_open_bill {
            return Some("New credits come after the payment".to_string());
        }
        let day = self.opens_at?.format("%B %-d");
        Some(format!("New credits come on {day}"))
    }

    fn build_link(&self) -> Option<MailLink> {
        let link = self.link.as_ref().filter(|_| self.owner.is_none())?;
        let label = if self.has_open_bill {
            SEE_BILL
        } else {
            CREDITS
        };
        Some(MailLink::new(label, link))
    }

    fn format_line(&self) -> String {
        let lines = [Some(self.format_title()), self.format_next()];
        lines.into_iter().flatten().collect::<Vec<_>>().join(". ")
    }
}

impl BatchLetter {
    fn count_waiting(&self) -> usize {
        self.credits.as_ref().map_or(0, |credits| credits.count)
    }

    fn format_title(&self) -> String {
        let news = self.credits.as_ref();
        if let Some(news) = news.filter(|news| news.count == self.count) {
            return news.format_title();
        }
        match (self.ready, self.count) {
            (0, _) => "kilat could not write your posts".to_string(),
            (1, 1) => "your post is ready".to_string(),
            (ready, count) if ready == count => format!("your {count} posts are ready"),
            (1, count) => format!("1 of your {count} posts is ready"),
            (ready, count) => format!("{ready} of your {count} posts are ready"),
        }
    }

    fn list_texts(&self) -> Vec<String> {
        let line = self.first_line.as_ref();
        let first = line.map(|line| format!("The first one starts with “{line}”"));
        let read = "You read each one before it goes out".to_string();
        let lost = "You used no credits for a post that did not work".to_string();
        let read = (self.ready > 0).then_some(read);
        let has_lost = self.ready + self.count_waiting() < self.count;
        let lost = has_lost.then_some(lost);
        let news = self.credits.as_ref();
        let few = match news {
            Some(news) if news.count == self.count => news.format_next(),
            Some(news) => Some(news.format_line()),
            None => self.weekly.and_then(format_few_line),
        };
        let owner = news.and_then(|news| news.owner.as_ref());
        let owner = owner.map(|owner| format!("{owner} can add credits"));
        let texts = [first, few, owner, read, lost];
        texts.into_iter().flatten().collect()
    }

    pub fn build_mail(&self) -> Mail {
        let title = self.format_title();
        let is_waiting = self.count_waiting() == self.count;
        let news = self.credits.as_ref().and_then(CreditNews::build_link);
        let read = |label| MailLink::new(label, &self.link);
        let (button, credits) = match news {
            Some(link) if is_waiting => (link, None),
            None if is_waiting => (read("See my week"), None),
            news if self.ready == 0 => (read("Try again"), news),
            news => (read("Read my posts"), news),
        };
        let subject = build_subject("", &title);
        let why = self.weekly.map_or(WHY_LINE, |_| WEEKLY_LINE);
        let few = self.weekly.and_then(|end| end.reason);
        let follow = self.follow_link.as_ref();
        let follow = follow.filter(|_| few == Some(FewReason::Ideas));
        let follow = follow.map(|link| MailPart::Second(MailLink::new(FOLLOW, link)));
        let texts = self.list_texts().into_iter().map(MailPart::Text);
        MailPage::default()
            .add_parts(self.picture.clone().map(MailPart::Picture))
            .add_part(MailPart::Title(subject))
            .add_parts(texts)
            .add_part(MailPart::Button(button))
            .add_parts(credits.map(MailPart::Second))
            .add_parts(follow)
            .add_part(MailPart::End(why.to_string()))
            .build_mail(&self.to, &build_subject(&self.brand, &title))
    }
}

#[cfg(test)]
#[path = "batch_mail_tests.rs"]
mod tests;
