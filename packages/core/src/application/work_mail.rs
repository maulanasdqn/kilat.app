use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;

const SUBJECT: &str = "Get all your work from kilat";
const TEXT: &str = "One file has a folder for each post, with the words, the pictures and the \
    video";
const NOTE: &str = "Open this email on a computer. A phone has less space for a large file";

pub fn build_work_mail((to, link): (&str, &str), brand: &str) -> Mail {
    let title = if brand.trim().is_empty() {
        "Your work is ready to download".to_string()
    } else {
        format!("The work of {} is ready to download", brand.trim())
    };
    MailPage::default()
        .add_part(MailPart::Title(title))
        .add_part(MailPart::Text(TEXT.to_string()))
        .add_part(MailPart::Button(MailLink::new("Download my work", link)))
        .add_part(MailPart::Note(NOTE.to_string()))
        .build_mail(to, SUBJECT)
}

#[cfg(test)]
#[path = "work_mail_tests.rs"]
mod tests;
