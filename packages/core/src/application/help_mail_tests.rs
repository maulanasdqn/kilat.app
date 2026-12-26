use super::*;

#[test]
fn write_help_mail() {
    let note = HelpNote {
        text: "It stopped two times.\n\nI need it for Thursday.".to_string(),
        email: "mia@example.com".to_string(),
        brand: "Northbeam".to_string(),
        device: Some("iPhone, Safari".to_string()),
        page: Some("/create".to_string()),
        post: Some(HelpPost {
            id: "a1".to_string(),
            title: "Cold brew".to_string(),
            problem: Some("The video stopped".to_string()),
        }),
    };
    let mail = note.build_mail("help@example.com");
    assert_eq!(mail.to, "help@example.com");
    assert_eq!(mail.reply_to.as_deref(), Some("mia@example.com"));
    assert_eq!(mail.subject, "Help: It stopped two times.");
    let lines: Vec<&str> = mail.text.lines().filter(|line| !line.is_empty()).collect();
    assert_eq!(
        lines,
        [
            "It stopped two times.",
            "I need it for Thursday.",
            "From: mia@example.com",
            "Brand: Northbeam",
            "Post: Cold brew, /create/posts/a1",
            "Its last message: The video stopped",
            "Page: /create",
            "Device: iPhone, Safari",
        ]
    );
}

#[test]
fn write_plain_help_mail() {
    let note = HelpNote {
        text: "a".repeat(200),
        email: "mia@example.com".to_string(),
        brand: String::new(),
        device: None,
        page: None,
        post: None,
    };
    let mail = note.build_mail("help@example.com");
    assert_eq!(mail.subject.len(), 66);
    assert!(!mail.text.contains("Brand") && !mail.text.contains("Post"));
}
