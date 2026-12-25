use super::*;

fn build_letter(ready: usize, count: usize) -> BatchLetter {
    BatchLetter {
        to: "a@example.com".into(),
        brand: "Glow".into(),
        link: "https://kilat.test/publish/week".into(),
        first_line: (ready > 0).then(|| "When were your beans roasted?".into()),
        picture: None,
        ready,
        count,
    }
}

#[test]
fn write_batch_mails() {
    let mail = build_letter(4, 4).build_mail();
    assert_eq!(mail.subject, "Glow: your 4 posts are ready");
    assert!(mail.text.contains("When were your beans roasted?"));
    assert!(mail.text.contains("You read each one before it goes out"));
    assert!(mail.text.contains("https://kilat.test/publish/week"));
    assert!(!mail.text.contains("no credits"));
}

#[test]
fn write_mail_after_failure() {
    let mail = build_letter(3, 4).build_mail();
    assert_eq!(mail.subject, "Glow: 3 of your 4 posts are ready");
    assert!(mail
        .text
        .contains("You used no credits for a post that did not work"));
    let mail = build_letter(0, 4).build_mail();
    assert_eq!(mail.subject, "Glow: kilat could not write your posts");
    assert!(mail.text.contains("Try again"));
    let subject = build_letter(1, 1).build_mail().subject;
    assert_eq!(subject, "Glow: your post is ready");
}
