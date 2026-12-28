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
    Next(i64),
    Open(i64),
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
    let is_new = is_waiting(project, card) && desk.price.is_some() && desk.sent_count == 0;
    if is_new && desk.is_abroad {
        return EmailTurn::Abroad;
    }
    match desk.next_turn {
        Some(turn) if desk.find_open_email().is_some() => EmailTurn::Open(turn),
        Some(turn) => EmailTurn::Next(turn),
        None if desk.sent_count > 0 => EmailTurn::Sent,
        None => EmailTurn::Own,
    }
}

pub fn get_turn_name(turn: i64) -> &'static str {
    match turn {
        ..2 => "First",
        2 => "Second",
        _ => "Third",
    }
}

pub fn format_turn(turn: i64) -> String {
    format!("{} email", get_turn_name(turn).to_lowercase())
}

pub fn format_new_line(desk: &EmailDesk) -> String {
    let price = desk.price.unwrap_or_default();
    let line = if desk.get_turn() > 1 {
        "They did not answer. kilat writes a short email with a new reason"
    } else {
        "You read it and send it from your own address"
    };
    format!("{line}. It uses {price} credits")
}

pub fn format_country_line(website: Option<&str>) -> String {
    let rule = "For now, kilat writes only to companies in the US";
    match website {
        Some(_) => format!("kilat found no US address on their website. {rule}"),
        None => rule.to_string(),
    }
}

pub fn format_website_line(unread: Option<&str>) -> String {
    match unread {
        Some(website) => {
            format!("kilat could not read {website}. Correct the address, or go on with no website")
        }
        None => "kilat reads it and finds a good reason to write to them".to_string(),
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
    let state = desk.find_open_email().map(|email| email.state);
    state == Some(EmailState::Writing)
}

#[cfg(test)]
#[path = "email_words_tests.rs"]
mod tests;
