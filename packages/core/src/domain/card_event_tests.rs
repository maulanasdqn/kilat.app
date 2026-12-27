use super::*;

#[test]
fn list_changed_fields() {
    let old = CardFields {
        title: "Fern Hotel".to_string(),
        value: Some(100),
        ..CardFields::default()
    };
    let new = CardFields {
        value: Some(200),
        contact: "The kitchen manager".to_string(),
        ..old.clone()
    };
    let fields = vec!["contact".to_string(), "value".to_string()];
    let step = CardStep::build_change(&old, &new);
    assert_eq!(step, Some(CardStep::Changed { fields }));
    assert_eq!(CardStep::build_change(&old, &old), None);
}

#[test]
fn build_notes() {
    let text = "They want a sample".to_string();
    let note = CardStep::build_note("  They want a sample ").ok();
    assert_eq!(note, Some(CardStep::Note { text }));
    assert!(CardStep::build_note(" ").is_err());
    assert!(CardStep::build_note(&"a".repeat(LONGEST_NOTE + 1)).is_err());
}

#[test]
fn write_step_kind() {
    let status = "Emailed".to_string();
    let event = CardEvent::build((Uuid::nil(), None), CardStep::Added { status });
    let row = serde_json::json!(event);
    assert_eq!(row["kind"], "added");
    assert_eq!(row["status"], "Emailed");
    let read: CardEvent = serde_json::from_value(row).expect("The event is not valid.");
    assert_eq!(read, event);
}
