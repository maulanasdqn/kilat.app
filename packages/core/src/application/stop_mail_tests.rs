use super::StopNews;
use crate::application::post_mail::tests::build_letter;

fn build_text(post_count: usize) -> String {
    let news = StopNews {
        guest: "alex@pinehill.example",
        post_count,
        link: "https://kilat.test/yes?code=k1",
    };
    let mail = build_letter("Glow").build_stop_mail(&news);
    assert_eq!(
        mail.subject,
        "Glow: alex@pinehill.example stopped the emails"
    );
    assert_eq!(mail.stop_link, None);
    assert!(!mail.text.contains("Stop this email"), "{}", mail.text);
    mail.text
}

#[test]
fn write_stop_with_posts() {
    let text = build_text(6);
    assert!(text.contains("6 posts wait for your yes now"), "{text}");
    assert!(text.contains("Read them:\nhttps://kilat.test/yes?code=k1"));
    assert!(build_text(1).contains("1 post waits for your yes now"));
}

#[test]
fn write_stop_without_posts() {
    let text = build_text(0);
    assert!(text.contains("Your own posts go out with no yes now"));
    assert!(text.contains("/settings/team"), "{text}");
}
