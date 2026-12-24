use crate::domain::account::EmailLinkKind;
use crate::domain::mail_port::Mail;

const CONFIRM_SUBJECT: &str = "Confirm your email for kilat";
const NOTE_SUBJECT: &str = "kilat is near the limit for new posts";
const RESET_SUBJECT: &str = "Set a new password for kilat";

pub fn build_note_mail(to: &str, text: &str) -> Mail {
    Mail {
        to: to.to_string(),
        subject: NOTE_SUBJECT.to_string(),
        text: text.to_string(),
        stop_link: None,
    }
}

pub fn build_link_mail(kind: EmailLinkKind, to: &str, link: &str) -> Mail {
    let (subject, text) = match kind {
        EmailLinkKind::Confirm => (
            CONFIRM_SUBJECT,
            format!(
                "Open this link to confirm your email:\n{link}\n\n\
                 The link works for 7 days. Then you can follow shops.\n\
                 If you did not make a kilat account, ignore this email."
            ),
        ),
        EmailLinkKind::Reset => (
            RESET_SUBJECT,
            format!(
                "Open this link to set a new password:\n{link}\n\n\
                 The link works for 1 hour, one time.\n\
                 If you did not ask for it, ignore this email. Your password stays the same."
            ),
        ),
    };
    Mail {
        to: to.to_string(),
        subject: subject.to_string(),
        text,
        stop_link: None,
    }
}

pub fn get_link_path(kind: EmailLinkKind) -> &'static str {
    match kind {
        EmailLinkKind::Confirm => "/confirm-email",
        EmailLinkKind::Reset => "/new-password",
    }
}
