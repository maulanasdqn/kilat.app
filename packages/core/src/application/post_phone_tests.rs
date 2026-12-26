use super::*;
use crate::application::post_mail::tests::build_post;
use crate::domain::post::PostClaim;

#[test]
fn build_message_for_time() {
    let mut post = build_post("Fresh beans.");
    let message = build_phone_message(&post, "");
    assert_eq!(message.title, "Time to post on Instagram");
    assert_eq!(message.text, "Fresh beans");
    assert_eq!(message.path, format!("/publish/{}", post.id));
    assert_eq!(message.tag, post.id.to_string());
    let title = build_phone_message(&post, "Northbeam").title;
    assert_eq!(title, "Northbeam: time to post on Instagram");
    post.claims = vec![PostClaim {
        sentence: "Ours do.".to_string(),
        true_sentence: None,
        is_own: false,
        needs_link: false,
        price: None,
    }];
    let message = build_phone_message(&post, "");
    assert_eq!(message.text, "One sentence needs a check first");
    assert_eq!(message.path, format!("/create/posts/{}", post.id));
}
