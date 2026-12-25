use super::*;

#[test]
fn write_video_mails() {
    let mut letter = VideoLetter {
        to: "a@example.com".into(),
        brand: "Glow".into(),
        name: "Coffee grinder".into(),
        link: "https://kilat.test/create/1/video/file".into(),
        picture: Some("https://kilat.test/picture".into()),
    };
    let mail = letter.build_mail(true);
    let subject = "Glow: your video for Coffee grinder is ready";
    assert_eq!(mail.subject, subject);
    assert!(mail.text.contains(&letter.link));
    let html = mail.html.unwrap_or_default();
    assert!(html.contains("src=\"https://kilat.test/picture\""));
    letter.brand = String::new();
    let mail = letter.build_mail(false);
    let subject = "Your video for Coffee grinder did not work";
    assert_eq!(mail.subject, subject);
    assert!(mail.text.contains("You used no credits"));
}
