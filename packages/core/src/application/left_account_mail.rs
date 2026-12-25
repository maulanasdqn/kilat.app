use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const SUBJECT: &str = "You deleted your kilat account";

pub fn build_left_mail(to: &str, (last_day, link): (&str, &str)) -> Mail {
    let text = format!(
        "No planned post goes out, and we send no more emails. You can bring your account back until {last_day}"
    );
    MailPage::default()
        .add_part(MailPart::Title(SUBJECT.to_string()))
        .add_part(MailPart::Text(text))
        .add_part(MailPart::Button(MailLink::new(
            "Log in to bring it back",
            link,
        )))
        .add_part(MailPart::End(
            "It was not you? Log in, bring it back, and set a new password".to_string(),
        ))
        .build_mail(to, SUBJECT)
}
