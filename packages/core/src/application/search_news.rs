use url::form_urlencoded::byte_serialize;

use super::post_mail::build_subject;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::phone::PhoneMessage;
use crate::domain::source_search::SearchVisit;

const WHY_LINE: &str = "You get this email because you started this search and closed kilat";
const EMPTY_TEXT: &str = "We found no ads. Try other words";

pub struct SearchNews {
    pub brand: String,
    pub visit: SearchVisit,
    pub ad_count: i64,
}

fn encode_value(text: &str) -> String {
    let encoded: String = byte_serialize(text.as_bytes()).collect();
    encoded.replace('+', "%20")
}

impl SearchNews {
    pub fn build_path(&self) -> String {
        let word = encode_value(&self.visit.word);
        let country = encode_value(&self.visit.country);
        format!("/explorer/looking?word={word}&country={country}")
    }

    fn format_title(&self) -> String {
        format!("your search for {} is ready", self.visit.word)
    }

    fn format_count(&self) -> String {
        match self.ad_count {
            0 => EMPTY_TEXT.to_string(),
            1 => "We found 1 ad".to_string(),
            count => format!("We found {count} ads"),
        }
    }

    pub fn build_message(&self) -> PhoneMessage {
        let path = self.build_path();
        PhoneMessage {
            title: build_subject(&self.brand, &self.format_title()),
            text: self.format_count(),
            tag: path.clone(),
            path,
        }
    }

    pub fn build_mail(&self, to: &str, link: &str) -> Mail {
        let title = self.format_title();
        MailPage::default()
            .add_part(MailPart::Title(build_subject("", &title)))
            .add_part(MailPart::Text(self.format_count()))
            .add_part(MailPart::Button(MailLink::new("See the ads", link)))
            .add_part(MailPart::End(WHY_LINE.to_string()))
            .build_mail(to, &build_subject(&self.brand, &title))
    }
}

#[cfg(test)]
#[path = "search_news_tests.rs"]
mod tests;
