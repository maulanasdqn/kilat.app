use super::*;

fn build_contact(state: ContactState, has_refusal: bool) -> CompanyContact {
    CompanyContact {
        state,
        address: None,
        page: None,
        page_url: None,
        has_refusal,
    }
}

#[test]
fn write_contact_lines() {
    assert!(format_contact(None).starts_with("kilat looks for it"));
    let found = build_contact(ContactState::Found, false);
    assert_eq!(format_contact(Some(&found)), "");
    let refused = build_contact(ContactState::Found, true);
    assert!(format_contact(Some(&refused)).starts_with("They said no"));
    let abroad = build_contact(ContactState::Abroad, false);
    assert!(format_contact(Some(&abroad)).starts_with("Not in the US"));
}

#[test]
fn write_page_names() {
    let pages = [
        (ContactPage::Contact, "From their contact page"),
        (ContactPage::Other, "From a page of their website"),
    ];
    for (page, line) in pages {
        assert_eq!(format_page(page), line);
    }
}
