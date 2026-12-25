use crate::domain::account::EmailLinkKind;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const CONFIRM_SUBJECT: &str = "Confirm your email for kilat";
const NOTE_SUBJECT: &str = "kilat is near the limit for new posts";
const RESET_SUBJECT: &str = "Set a new password for kilat";

pub fn build_note_mail(to: &str, text: &str) -> Mail {
    MailPage::default()
        .add_part(MailPart::Title(NOTE_SUBJECT.to_string()))
        .add_part(MailPart::Text(text.to_string()))
        .build_mail(to, NOTE_SUBJECT)
}

fn build_link_page(kind: EmailLinkKind, to: &str, link: &str) -> MailPage {
    let (title, text, label) = match kind {
        EmailLinkKind::Confirm => (
            "Is this your email?",
            format!("Confirm {to}. Then kilat can remind you when it is time to post"),
            "Confirm my email",
        ),
        EmailLinkKind::Reset => (
            "Set a new password",
            format!("You asked for a new password for {to}"),
            "Set a new password",
        ),
    };
    let (life, end) = match kind {
        EmailLinkKind::Confirm => (
            "The link works for 7 days",
            "You did not make a kilat account? Then do nothing. We do not write to you again",
        ),
        EmailLinkKind::Reset => (
            "The link works for 1 hour, one time",
            "You did not ask for it? Then do nothing. Your password stays the same",
        ),
    };
    MailPage::default()
        .add_part(MailPart::Title(title.to_string()))
        .add_part(MailPart::Text(text))
        .add_part(MailPart::Button(MailLink::new(label, link)))
        .add_part(MailPart::Note(life.to_string()))
        .add_part(MailPart::End(end.to_string()))
}

pub fn build_link_mail(kind: EmailLinkKind, to: &str, link: &str) -> Mail {
    let subject = match kind {
        EmailLinkKind::Confirm => CONFIRM_SUBJECT,
        EmailLinkKind::Reset => RESET_SUBJECT,
    };
    build_link_page(kind, to, link).build_mail(to, subject)
}

pub fn get_link_path(kind: EmailLinkKind) -> &'static str {
    match kind {
        EmailLinkKind::Confirm => "/confirm-email",
        EmailLinkKind::Reset => "/new-password",
    }
}
