use crate::api::client::ApiError;
use crate::api::company_list::CompanyLook;
use crate::api::company_list::CompanyWords;
use crate::api::sales_calls::ContactState;

const BAD_REQUEST: u16 = 400;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowState {
    Waiting,
    Ready(CompanyLook),
    Failed(String),
    Wrong(String),
}

impl RowState {
    pub fn build_failed(error: &ApiError) -> Self {
        let text = error.to_string().trim_end_matches('.').to_string();
        match error {
            ApiError::Status(BAD_REQUEST, _) => Self::Wrong(text),
            _ => Self::Failed(text),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompanyRow {
    pub website: String,
    pub state: RowState,
    pub is_chosen: bool,
    pub email: String,
}

pub fn list_websites(text: &str) -> Vec<String> {
    let mut websites: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim().to_lowercase();
        let rest = line.split_once("://").map_or(&*line, |(_, rest)| rest);
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        let host = host.trim_start_matches("www.").to_string();
        if !host.is_empty() && !websites.contains(&host) {
            websites.push(host);
        }
    }
    websites
}

impl CompanyRow {
    pub fn build(website: String) -> Self {
        Self {
            website,
            state: RowState::Waiting,
            is_chosen: false,
            email: String::new(),
        }
    }

    pub fn save_look(&mut self, look: CompanyLook) {
        let contact = look.contact.as_ref();
        let address = contact.and_then(|contact| contact.address.clone());
        let is_open = contact.is_some_and(|contact| !contact.has_refusal);
        self.is_chosen = is_open && address.is_some();
        self.email = address.unwrap_or_default();
        self.state = RowState::Ready(look);
    }

    pub fn find_contact_state(&self) -> Option<ContactState> {
        match &self.state {
            RowState::Ready(look) => look.contact.as_ref().map(|contact| contact.state),
            _ => None,
        }
    }

    fn is_found(&self) -> bool {
        self.can_choose() && self.find_contact_state() == Some(ContactState::Found)
    }

    pub fn can_choose(&self) -> bool {
        let RowState::Ready(look) = &self.state else {
            return false;
        };
        let contact = look.contact.as_ref();
        contact.is_some_and(|contact| !contact.has_refusal && contact.state != ContactState::Unread)
    }

    pub fn can_try(&self) -> bool {
        let is_failed = matches!(self.state, RowState::Failed(_));
        is_failed || self.find_contact_state() == Some(ContactState::Unread)
    }

    pub fn get_title(&self) -> String {
        match &self.state {
            RowState::Ready(look) => look.title.clone(),
            _ => self.website.clone(),
        }
    }

    pub fn build_words(&self) -> Option<CompanyWords> {
        let is_chosen = self.is_chosen && self.can_choose();
        is_chosen.then(|| CompanyWords {
            title: self.get_title(),
            website: self.website.clone(),
            email: self.email.trim().to_string(),
        })
    }

    pub fn format_line(&self, project: &(String, String)) -> String {
        let look = match &self.state {
            RowState::Waiting => return "kilat reads their website".to_string(),
            RowState::Failed(text) | RowState::Wrong(text) => return text.clone(),
            RowState::Ready(look) => look,
        };
        if let Some(number) = look.card_number {
            return format!("Already in {}, {}-{number}", project.0, project.1);
        }
        let line = match look.contact.as_ref() {
            Some(contact) if contact.has_refusal => {
                "They said no. kilat writes no more emails for them"
            }
            Some(contact) => match contact.state {
                ContactState::Found => return self.email.clone(),
                ContactState::Missing => "No email address on their website",
                ContactState::Closed => {
                    "Their website says that nobody may use its address for offers"
                }
                ContactState::Abroad => "Not in the US",
                ContactState::Unread => "kilat could not read this website",
            },
            None => "",
        };
        line.to_string()
    }
}

pub fn count_waiting(rows: &[CompanyRow]) -> usize {
    let waiting = rows.iter().filter(|row| row.state == RowState::Waiting);
    waiting.count()
}

pub fn format_companies(count: usize) -> String {
    let ending = if count == 1 { "company" } else { "companies" };
    format!("{count} {ending}")
}

pub fn format_ready(rows: &[CompanyRow]) -> String {
    let ready = rows.iter().filter(|row| row.is_found()).count();
    if ready == 0 && count_waiting(rows) > 0 {
        return "kilat looks for them".to_string();
    }
    let verb = if ready == 1 { "is" } else { "are" };
    format!("{} {verb} ready", format_companies(ready))
}

pub fn format_progress(rows: &[CompanyRow]) -> String {
    match count_waiting(rows) {
        0 => "Take away the ones that you do not want".to_string(),
        1 => "kilat reads 1 more website".to_string(),
        count => format!("kilat reads {count} more websites"),
    }
}

#[cfg(test)]
#[path = "company_row_tests.rs"]
mod tests;
