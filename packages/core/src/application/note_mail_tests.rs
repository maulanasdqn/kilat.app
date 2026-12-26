use super::LateNote;
use crate::application::post_mail::tests::{build_letter, build_post, read_moment};

#[test]
fn write_late_note() {
    let post = build_post("Fresh beans?").build_given(Some("alex@example.com".into()));
    let note = LateNote {
        post: &post,
        reader: "ben@example.com",
        text: "The price is old",
    };
    let now = read_moment("2026-12-25T10:00:00Z");
    let mail = build_letter("Glow").build_note_mail(&note, now);
    assert_eq!(
        mail.subject,
        "Glow: ben@example.com sent a note about your post"
    );
    assert_eq!(mail.stop_link, None);
    assert!(!mail.text.contains("Stop this email"));
    for words in [
        "“The price is old”",
        "The post has a yes, and this note does not stop it: Instagram, today 6:00 PM",
        "/create/posts/",
    ] {
        assert!(mail.text.contains(words), "{words} is not in the email");
    }
    let post = post.clone().build_with_wish("No price", None);
    let post = post.expect("The note has words.");
    let mail = build_letter("Glow").build_note_mail(
        &LateNote {
            post: &post,
            ..note
        },
        now,
    );
    assert!(mail.text.contains("The post waits for your change"));
    assert!(!mail.text.contains("No price"));
}
