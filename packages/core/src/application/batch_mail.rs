use super::empty_week_mail::FOLLOW;
use super::post_mail::build_subject;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::weekly_posts::{FewReason, WeeklyEnd};

const WHY_LINE: &str = "You get this email because you wrote your week and closed kilat";
const WEEKLY_LINE: &str = "You get this email because kilat makes your posts each week. \
    You can stop it on the page Publish";

pub struct BatchLetter {
    pub to: String,
    pub brand: String,
    pub link: String,
    pub follow_link: String,
    pub first_line: Option<String>,
    pub picture: Option<String>,
    pub ready: usize,
    pub count: usize,
    pub weekly: Option<WeeklyEnd>,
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
        FewReason::Ideas => format!("kilat found {made} good ideas this week, not {wanted}"),
        FewReason::Credits | FewReason::TrialOver | FewReason::PlanOver => {
            format!("You had credits for {made} this week, not {wanted}")
        }
    })
}

impl BatchLetter {
    fn format_title(&self) -> String {
        match (self.ready, self.count) {
            (0, _) => "kilat could not write your posts".to_string(),
            (1, 1) => "your post is ready".to_string(),
            (ready, count) if ready == count => format!("your {count} posts are ready"),
            (ready, count) => format!("{ready} of your {count} posts are ready"),
        }
    }

    fn list_texts(&self) -> Vec<String> {
        let line = self.first_line.as_ref();
        let first = line.map(|line| format!("The first one starts with “{line}”"));
        let read = "You read each one before it goes out".to_string();
        let lost = "You used no credits for a post that did not work".to_string();
        let read = (self.ready > 0).then_some(read);
        let lost = (self.ready < self.count).then_some(lost);
        let few = self.weekly.and_then(format_few_line);
        [first, few, read, lost].into_iter().flatten().collect()
    }

    pub fn build_mail(&self) -> Mail {
        let title = self.format_title();
        let label = if self.ready == 0 {
            "Try again"
        } else {
            "Read my posts"
        };
        let subject = build_subject("", &title);
        let why = self.weekly.map_or(WHY_LINE, |_| WEEKLY_LINE);
        let few = self.weekly.and_then(|end| end.reason);
        let follow = (few == Some(FewReason::Ideas))
            .then(|| MailPart::Second(MailLink::new(FOLLOW, &self.follow_link)));
        let texts = self.list_texts().into_iter().map(MailPart::Text);
        MailPage::default()
            .add_parts(self.picture.clone().map(MailPart::Picture))
            .add_part(MailPart::Title(subject))
            .add_parts(texts)
            .add_part(MailPart::Button(MailLink::new(label, &self.link)))
            .add_parts(follow)
            .add_part(MailPart::End(why.to_string()))
            .build_mail(&self.to, &build_subject(&self.brand, &title))
    }
}

#[cfg(test)]
#[path = "batch_mail_tests.rs"]
mod tests;
