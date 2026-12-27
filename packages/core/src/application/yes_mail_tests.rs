use super::{YesAnswer, YesAsk};
use crate::application::post_mail::tests::{build_letter, build_post, read_moment};
use crate::domain::post_yes::YesStep;

const LINK: &str = "https://kilat.test/yes?code=k1";
const NOW: &str = "2026-12-25T10:00:00Z";

fn build_ask(posts: &[super::Post], is_second: bool) -> YesAsk<'_> {
    YesAsk {
        posts,
        maker: Some("robin@example.com"),
        is_change: false,
        is_second,
        link: LINK,
        sender: None,
    }
}

#[test]
fn write_ask_for_post() {
    let posts = [build_post("Fresh beans?")];
    let letter = build_letter("Glow");
    let mail = letter.build_ask_mail(&build_ask(&posts, false), read_moment(NOW));
    assert_eq!(mail.subject, "Glow: can this post go out today?");
    for words in [
        "Can this post go out today?",
        "robin@example.com made it for Instagram, today 6:00 PM",
        "Fresh beans?\nOurs do.",
        "Say yes or ask for a change:\nhttps://kilat.test/yes?code=k1",
        "No post goes out before you say yes",
    ] {
        assert!(mail.text.contains(words), "{words} is not in the email");
    }
    let ask = YesAsk {
        is_change: true,
        ..build_ask(&posts, false)
    };
    let mail = letter.build_ask_mail(&ask, read_moment(NOW));
    let line = "robin@example.com changed it for Instagram, today 6:00 PM";
    assert!(mail.text.contains(line));
    let mail = letter.build_ask_mail(&build_ask(&posts, true), read_moment(NOW));
    assert_eq!(mail.subject, "Glow: this post still waits for your yes");
}

#[test]
fn write_ask_to_guest() {
    let posts = [build_post("Fresh beans?")];
    let ask = YesAsk {
        sender: Some("nora@example.com"),
        ..build_ask(&posts, false)
    };
    let mail = build_letter("Glow").build_ask_mail(&ask, read_moment(NOW));
    for words in [
        "You need no account. No post goes out before you say yes",
        "nora@example.com asked you to say yes to the posts of Glow",
    ] {
        assert!(mail.text.contains(words), "{words} is not in the email");
    }
}

#[test]
fn write_ask_for_posts() {
    let posts = [build_post("Fresh beans?"), build_post("Cold brew.")];
    let ask = build_ask(&posts, false);
    let mail = build_letter("Glow").build_ask_mail(&ask, read_moment(NOW));
    assert_eq!(mail.subject, "Glow: can these 2 posts go out?");
    assert!(mail.text.contains("Cold brew"));
    assert!(mail.text.contains("Instagram, today 6:00 PM"));
    for post in &posts {
        let link = format!("{LINK}&post={}", post.id);
        assert!(mail.text.contains(&link), "{link} is not in the email");
    }
}

#[test]
fn write_answer_to_editor() {
    let post = build_post("Fresh beans?").build_asked();
    let changed = post.clone().build_with_wish("Take out the price", None);
    let changed = [changed.expect("The wish has words.")];
    let mut answer = YesAnswer {
        posts: &changed,
        reader: "nora@example.com",
        step: YesStep::Change,
        has_lost_maker: false,
    };
    let mail = build_letter("Glow").build_answer_mail(&answer, read_moment(NOW));
    assert!(mail.subject.ends_with("nora@example.com asks for a change"));
    assert!(mail.text.contains("“Take out the price”"));
    assert!(mail.text.contains(&format!("/create/posts/{}", post.id)));
    let given = [post.build_given(None)];
    answer.posts = &given;
    answer.step = YesStep::Given;
    let mail = build_letter("Glow").build_answer_mail(&answer, read_moment(NOW));
    assert!(mail.text.contains("nora@example.com said yes to your post"));
    assert!(mail.text.contains("because you asked for a yes"));
    answer.has_lost_maker = true;
    let lost = build_letter("Glow").build_answer_mail(&answer, read_moment(NOW));
    assert!(lost.text.contains("nora@example.com said yes to a post"));
    assert!(lost.text.contains("is not in the team now"));
    assert!(mail.text.contains("Instagram, today 6:00 PM"));
}
