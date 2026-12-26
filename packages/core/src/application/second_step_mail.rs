use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepNews {
    On,
    Off,
    Codes,
    Phone,
}

impl StepNews {
    fn get_words(self) -> [&'static str; 2] {
        match self {
            Self::On => [
                "The second step to log in is on",
                "A new device needs your password and a code from your phone",
            ],
            Self::Off => [
                "The second step to log in is off",
                "Your password is enough to log in now",
            ],
            Self::Codes => [
                "You have new backup codes for kilat",
                "The old backup codes do not work now",
            ],
            Self::Phone => [
                "Your kilat codes come from a new phone",
                "The codes from the old phone do not work now",
            ],
        }
    }
}

pub fn build_step_mail((to, link): (&str, &str), news: StepNews) -> Mail {
    let [subject, text] = news.get_words();
    MailPage::default()
        .add_part(MailPart::Title(subject.to_string()))
        .add_part(MailPart::Text(text.to_string()))
        .add_part(MailPart::Note(
            "It was not you? Set a new password at once".to_string(),
        ))
        .add_part(MailPart::Button(MailLink::new("Set a new password", link)))
        .build_mail(to, subject)
}
