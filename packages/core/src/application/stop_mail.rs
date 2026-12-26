use super::post_mail::Letter;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const FREE_LINE: &str = "Your own posts go out with no yes now";
const TEAM_LABEL: &str = "See who says yes";
const END: &str = "You get this email because this person said yes to your posts";

pub struct StopNews<'a> {
    pub guest: &'a str,
    pub post_count: usize,
    pub link: &'a str,
}

impl StopNews<'_> {
    fn build_wait_line(&self) -> Option<(String, &'static str)> {
        match self.post_count {
            0 => None,
            1 => Some(("1 post waits for your yes now".to_string(), "Read it")),
            count => Some((format!("{count} posts wait for your yes now"), "Read them")),
        }
    }
}

impl Letter {
    pub fn build_stop_mail(&self, news: &StopNews) -> Mail {
        let title = format!("{} stopped the emails", news.guest);
        let (text, action) = if let Some((line, label)) = news.build_wait_line() {
            let text = format!("{line}. New posts of your own go out with no yes");
            (text, MailLink::new(label, news.link))
        } else {
            let page = format!("{}/settings/team", self.site_url.trim_end_matches('/'));
            (FREE_LINE.to_string(), MailLink::new(TEAM_LABEL, page))
        };
        let page = MailPage::default()
            .add_part(MailPart::Title(title.clone()))
            .add_part(MailPart::Text(text))
            .add_part(MailPart::Button(action))
            .add_part(MailPart::End(END.to_string()));
        self.build_news_mail(&title, &page)
    }
}

#[cfg(test)]
#[path = "stop_mail_tests.rs"]
mod tests;
