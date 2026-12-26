use chrono::{DateTime, Utc};

use super::post_mail::Letter;
use super::yes_mail::format_plan;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::post::Post;
use crate::domain::post_yes::YesStep;

const END: &str = "You get this email because this person says yes to your posts";
const CHANGE_LINE: &str = "The post waits for your change";

pub struct LateNote<'a> {
    pub post: &'a Post,
    pub reader: &'a str,
    pub text: &'a str,
}

fn format_state(post: &Post, now: DateTime<Utc>) -> String {
    if post.find_yes_step() == YesStep::Change {
        return CHANGE_LINE.to_string();
    }
    let plan = format_plan(post, now);
    format!("The post has a yes, and this note does not stop it: {plan}")
}

impl Letter {
    pub fn build_note_mail(&self, note: &LateNote, now: DateTime<Utc>) -> Mail {
        let title = format!("{} sent a note about your post", note.reader);
        let link = format!("{}/create/posts/{}", self.site_url, note.post.id);
        let action = MailLink::new("Open the post", link);
        let row = self.build_yes_row(note.post, (format!("“{}”", note.text), action));
        let page = MailPage::default()
            .add_part(MailPart::Title(title.clone()))
            .add_part(MailPart::FirstRow(row))
            .add_part(MailPart::Text(format_state(note.post, now)))
            .add_part(MailPart::End(END.to_string()));
        self.build_news_mail(&title, &page)
    }
}

#[cfg(test)]
#[path = "note_mail_tests.rs"]
mod tests;
