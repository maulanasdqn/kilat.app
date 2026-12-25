use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const LINK_SUBJECT: &str = "Use this email for kilat";
const USED_SUBJECT: &str = "You have a kilat account with this email";
const OLD_SUBJECT: &str = "Your kilat email changed";

pub fn build_new_email_mail(to: &str, link: &str) -> Mail {
    let text = format!("Open the link, and you log in with {to}");
    MailPage::default()
        .add_part(MailPart::Title(LINK_SUBJECT.to_string()))
        .add_part(MailPart::Text(text))
        .add_part(MailPart::Button(MailLink::new("Use this email", link)))
        .add_part(MailPart::Note(
            "The link works for 1 day, one time".to_string(),
        ))
        .add_part(MailPart::End(
            "You did not ask for it? Then do nothing. Nothing changes".to_string(),
        ))
        .build_mail(to, LINK_SUBJECT)
}

pub fn build_used_email_mail(to: &str, link: &str) -> Mail {
    let text = format!(
        "Somebody wanted to use {to} for a different kilat account. It has an account, so nothing changed"
    );
    MailPage::default()
        .add_part(MailPart::Title(USED_SUBJECT.to_string()))
        .add_part(MailPart::Text(text))
        .add_part(MailPart::Button(MailLink::new("Log in", link)))
        .add_part(MailPart::End(
            "It was not you? Then do nothing. Your account stays the same".to_string(),
        ))
        .build_mail(to, USED_SUBJECT)
}

pub fn build_old_email_mail(to: &str, support: Option<&str>) -> Mail {
    let end = support.map_or_else(
        || "It was not you? Then set a new password with your new email".to_string(),
        |support| format!("It was not you? Write to {support} at once"),
    );
    let text = format!("Your account has a new email. You cannot log in with {to} now");
    MailPage::default()
        .add_part(MailPart::Title(OLD_SUBJECT.to_string()))
        .add_part(MailPart::Text(text))
        .add_part(MailPart::End(end))
        .build_mail(to, OLD_SUBJECT)
}
