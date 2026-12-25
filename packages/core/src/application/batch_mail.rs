use super::post_mail::build_subject;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const WHY_LINE: &str = "You get this email because you wrote your week and closed kilat";

pub struct BatchLetter {
    pub to: String,
    pub brand: String,
    pub link: String,
    pub first_line: Option<String>,
    pub picture: Option<String>,
    pub ready: usize,
    pub count: usize,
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
        [first, read, lost].into_iter().flatten().collect()
    }

    pub fn build_mail(&self) -> Mail {
        let title = self.format_title();
        let label = if self.ready == 0 {
            "Try again"
        } else {
            "Read my posts"
        };
        let subject = build_subject("", &title);
        let texts = self.list_texts().into_iter().map(MailPart::Text);
        MailPage::default()
            .add_parts(self.picture.clone().map(MailPart::Picture))
            .add_part(MailPart::Title(subject))
            .add_parts(texts)
            .add_part(MailPart::Button(MailLink::new(label, &self.link)))
            .add_part(MailPart::End(WHY_LINE.to_string()))
            .build_mail(&self.to, &build_subject(&self.brand, &title))
    }
}

#[cfg(test)]
#[path = "batch_mail_tests.rs"]
mod tests;
