use super::*;
use crate::api::sales_calls::CompanyContact;

fn build_look(state: ContactState, address: Option<&str>) -> CompanyLook {
    CompanyLook {
        title: "Harbor Roast".to_string(),
        website: "harbor.example".to_string(),
        card_number: None,
        contact: Some(CompanyContact {
            state,
            address: address.map(str::to_string),
            page: None,
            page_url: None,
            has_refusal: false,
        }),
    }
}

fn build_row(look: CompanyLook) -> CompanyRow {
    let mut row = CompanyRow::build("harbor.example".to_string());
    row.save_look(look);
    row
}

fn build_project() -> (String, String) {
    ("Sales".to_string(), "SAL".to_string())
}

#[test]
fn read_pasted_websites() {
    let text = "harbor.example\n\n https://www.Harbor.example/menu \nfern.example/\n";
    assert_eq!(list_websites(text), ["harbor.example", "fern.example"]);
    assert!(list_websites(" \n").is_empty());
}

#[test]
fn select_found_company() {
    let found = build_row(build_look(ContactState::Found, Some("hi@harbor.example")));
    assert!(found.is_chosen);
    assert_eq!(found.format_line(&build_project()), "hi@harbor.example");
    let words = found.build_words().map(|words| words.email);
    assert_eq!(words.as_deref(), Some("hi@harbor.example"));
    let missing = build_row(build_look(ContactState::Missing, None));
    assert!(!missing.is_chosen && missing.can_choose());
    assert_eq!(missing.build_words(), None);
}

#[test]
fn hide_closed_choices() {
    let mut look = build_look(ContactState::Found, Some("hi@harbor.example"));
    look.contact = look.contact.map(|contact| CompanyContact {
        has_refusal: true,
        ..contact
    });
    let refused = build_row(look.clone());
    assert!(!refused.is_chosen && !refused.can_choose());
    let known = build_row(CompanyLook {
        card_number: Some(4),
        contact: None,
        ..look
    });
    assert!(!known.can_choose() && !known.can_try());
    assert_eq!(
        known.format_line(&build_project()),
        "Already in Sales, SAL-4"
    );
    let unread = build_row(build_look(ContactState::Unread, None));
    assert!(unread.can_try() && !unread.can_choose());
}

#[test]
fn hide_try_when_wrong() {
    let mut row = CompanyRow::build("instagram.com".to_string());
    row.state = RowState::build_failed(&ApiError::Status(400, "Not a website.".to_string()));
    assert!(!row.can_try());
    assert_eq!(row.format_line(&build_project()), "Not a website");
    row.state = RowState::build_failed(&ApiError::Status(502, "Later.".to_string()));
    assert!(row.can_try());
}

#[test]
fn count_ready_rows() {
    let ready = build_row(build_look(ContactState::Found, Some("hi@harbor.example")));
    let missing = build_row(build_look(ContactState::Missing, None));
    let waiting = CompanyRow::build("fern.example".to_string());
    assert_eq!(
        format_ready(std::slice::from_ref(&waiting)),
        "kilat looks for them"
    );
    let rows = [ready, missing, waiting];
    assert_eq!(format_ready(&rows), "1 company is ready");
    assert_eq!(format_progress(&rows), "kilat reads 1 more website");
    assert_eq!(format_ready(&[]), "0 companies are ready");
}
