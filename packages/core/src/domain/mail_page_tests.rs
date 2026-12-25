use super::*;

#[test]
fn write_both_versions() {
    let mail = MailPage::default()
        .add_part(MailPart::Picture("https://kilat.test/a".to_string()))
        .add_part(MailPart::Title("Fresh beans".to_string()))
        .add_parts(None)
        .add_part(MailPart::Button(MailLink::new(
            "Post it",
            "https://kilat.test/b",
        )))
        .add_part(MailPart::Stop("https://kilat.test/c".to_string()))
        .build_mail("ana@example.com", "Time to post");
    assert_eq!(
        mail.text,
        "Fresh beans\n\nPost it:\nhttps://kilat.test/b\n\nStop this email: https://kilat.test/c\n"
    );
    let html = mail.html.expect("The email has no page.");
    for words in ["https://kilat.test/a", "Fresh beans</h1>", "Post it</a>"] {
        assert!(html.contains(words), "{words}: {html}");
    }
}
