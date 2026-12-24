use super::post_mail::build_subject;
use crate::domain::mail_port::Mail;

const WHY_LINE: &str = "You get this email because you made this video and closed kilat.";

pub struct VideoLetter {
    pub to: String,
    pub brand: String,
    pub name: String,
    pub link: String,
}

impl VideoLetter {
    pub fn build_mail(&self, is_ready: bool) -> Mail {
        let name = &self.name;
        let (subject, words) = if is_ready {
            (
                format!("your video for {name} is ready"),
                format!("Your video for {name} is ready.\n\nWatch it, plan it or save it to your phone:"),
            )
        } else {
            (
                format!("your video for {name} did not work"),
                format!(
                    "kilat could not make your video for {name}. You used no credits, and your \
                     words stay.\n\nOpen it and try again:"
                ),
            )
        };
        Mail {
            to: self.to.clone(),
            subject: build_subject(&self.brand, &subject),
            text: format!("{words}\n{}\n\n{WHY_LINE}\n", self.link),
            stop_link: None,
        }
    }
}

#[cfg(test)]
#[path = "video_mail_tests.rs"]
mod tests;
