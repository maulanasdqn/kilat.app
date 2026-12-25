use super::post_mail::build_subject;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const WHY_LINE: &str = "You get this email because you made this video and closed kilat";

pub struct VideoLetter {
    pub to: String,
    pub brand: String,
    pub name: String,
    pub link: String,
    pub picture: Option<String>,
}

impl VideoLetter {
    pub fn build_mail(&self, is_ready: bool) -> Mail {
        let name = &self.name;
        let (title, text, label) = if is_ready {
            (
                format!("your video for {name} is ready"),
                "Watch it, plan it or save it to your phone",
                "Watch my video",
            )
        } else {
            (
                format!("your video for {name} did not work"),
                "You used no credits, and your words stay",
                "Try again",
            )
        };
        let picture = self.picture.clone().map(MailPart::Picture);
        MailPage::default()
            .add_parts(picture)
            .add_part(MailPart::Title(build_subject("", &title)))
            .add_part(MailPart::Text(text.to_string()))
            .add_part(MailPart::Button(MailLink::new(label, &self.link)))
            .add_part(MailPart::End(WHY_LINE.to_string()))
            .build_mail(&self.to, &build_subject(&self.brand, &title))
    }
}

#[cfg(test)]
#[path = "video_mail_tests.rs"]
mod tests;
