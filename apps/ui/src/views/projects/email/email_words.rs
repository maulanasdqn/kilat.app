use crate::api::card_emails::EmailDesk;
use crate::api::card_emails::EmailReason;
use crate::api::card_emails::EmailState;
use crate::api::card_emails::EmailWords;
use crate::api::project_types::Project;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectStatus;
use crate::api::project_types::StatusType;
use crate::views::paged_list::encode_query_value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmailTurn {
    Closed,
    Abroad,
    Sent,
    First,
    Open,
    Own,
}

fn is_waiting(project: &Project, card: &ProjectCard) -> bool {
    let status = project.find_status(&card.status_id);
    status.is_some_and(|status| status.status_type == StatusType::Waiting)
}

pub fn find_email_turn(desk: &EmailDesk, (project, card): (&Project, &ProjectCard)) -> EmailTurn {
    if desk.has_no {
        return EmailTurn::Closed;
    }
    if desk.sent_count > 0 {
        return EmailTurn::Sent;
    }
    if desk.price.is_none() {
        return EmailTurn::Own;
    }
    if desk.email.is_some() {
        return EmailTurn::Open;
    }
    match (is_waiting(project, card), desk.is_abroad) {
        (true, true) => EmailTurn::Abroad,
        (true, false) => EmailTurn::First,
        (false, _) => EmailTurn::Own,
    }
}

pub fn build_whole_text(words: &EmailWords, end: Option<&str>) -> String {
    let parts = [Some(words.text.trim()), end];
    parts.into_iter().flatten().collect::<Vec<_>>().join("\n\n")
}

pub fn build_mail_link(address: &str, words: &EmailWords, end: Option<&str>) -> String {
    let text = build_whole_text(words, end).replace('\n', "\r\n");
    let (subject, text) = (
        encode_query_value(words.subject.trim()),
        encode_query_value(&text),
    );
    format!("mailto:{address}?subject={subject}&body={text}")
}

pub fn format_copied(words: &EmailWords, end: Option<&str>) -> String {
    format!(
        "{}\n\n{}",
        words.subject.trim(),
        build_whole_text(words, end)
    )
}

pub fn format_reason(reason: &EmailReason) -> String {
    match &reason.link {
        Some(_) => format!("\"{}\"", reason.text),
        None => format!("{}, from your facts", reason.text),
    }
}

pub fn format_site(link: &str) -> String {
    format!("See it on {}", link.trim_start_matches("https://"))
}

pub fn find_next_status<'a>(project: &'a Project, card: &ProjectCard) -> Option<&'a ProjectStatus> {
    if !is_waiting(project, card) {
        return project.find_status(&card.status_id);
    }
    let mut statuses = project.statuses.iter();
    let next = statuses.find(|row| row.is_fixed && row.status_type == StatusType::Active);
    next.or_else(|| project.find_status(&card.status_id))
}

pub fn is_writing(desk: &EmailDesk) -> bool {
    let state = desk.email.as_ref().map(|email| email.state);
    state == Some(EmailState::Writing)
}

#[cfg(test)]
#[path = "email_words_tests.rs"]
mod tests;
