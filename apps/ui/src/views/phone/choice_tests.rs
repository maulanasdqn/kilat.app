use super::*;

fn build_look(state: PhoneState, address: Option<&str>) -> PhoneLook {
    PhoneLook {
        state,
        address: address.map(String::from),
        is_home: true,
        is_hidden: false,
    }
}

fn build_view(is_open: bool, address: Option<&str>) -> PhoneView {
    PhoneView {
        is_open,
        public_key: "key".to_string(),
        address: address.map(String::from),
    }
}

fn find_state(look: (PhoneState, Option<&str>), view: (bool, Option<&str>)) -> PhoneState {
    merge_phone(build_look(look.0, look.1), &build_view(view.0, view.1)).state
}

#[test]
fn find_phone_state() {
    use PhoneState::{Ask, Blocked, Closed, Install, On};
    assert_eq!(find_state((Ask, Some("a")), (true, Some("a"))), On);
    assert_eq!(find_state((Ask, Some("a")), (true, Some("b"))), Ask);
    assert_eq!(find_state((Ask, None), (true, None)), Ask);
    assert_eq!(find_state((Blocked, None), (true, Some("a"))), Blocked);
    assert_eq!(find_state((Install, None), (true, None)), Install);
    assert_eq!(find_state((Ask, Some("a")), (false, Some("a"))), Closed);
}

#[test]
fn hide_card_for_later() {
    let mut look = build_look(PhoneState::Ask, None);
    assert!(look.can_offer() && look.is_first_start());
    look.is_home = false;
    assert!(look.can_offer() && !look.is_first_start());
    look.is_hidden = true;
    assert!(!look.can_offer());
    let on = build_look(PhoneState::On, Some("a"));
    assert!(!on.can_offer() && !on.is_first_start());
}

#[test]
fn read_browser_answer() {
    let text = r#"{"state":"install","address":null,"is_home":false,"is_hidden":false}"#;
    let look: PhoneLook = serde_json::from_str(text).expect("The answer is not valid.");
    assert_eq!(look.state, PhoneState::Install);
}
