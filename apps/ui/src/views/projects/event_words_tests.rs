use super::*;

const EVENTS: &str = include_str!("../../api/samples/card_events.json");

fn list_lines() -> Vec<Option<String>> {
    let events: Vec<CardEvent> = serde_json::from_str(EVENTS).unwrap();
    let people = [("me", "sam@example.com"), ("other", "robin@example.com")];
    let people = people.map(|(id, email)| ProjectPerson {
        id: id.to_string(),
        email: email.to_string(),
    });
    let events = events.iter().map(|event| {
        let person = format_person(event, &people, "sam@example.com");
        format_step(&person, &event.step)
    });
    events.collect()
}

#[test]
fn format_each_step() {
    let wanted = [
        Some("You added it to Emailed"),
        Some("robin@example.com moved it from Emailed to Replied"),
        None,
        Some("A person who left changed the value"),
        Some("Your API key changed the contact, the email address and the value"),
        Some("You sent an email to hello@fern.example"),
        Some("hello@fern.example said no. robin@example.com wrote it down"),
    ];
    assert_eq!(list_lines(), wanted.map(|line| line.map(str::to_string)));
}
