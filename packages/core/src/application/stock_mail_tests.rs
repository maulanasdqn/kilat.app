use super::super::post_mail::tests::{build_letter, build_post, read_moment};
use super::super::post_phone::build_phone_message;
use super::*;
use crate::domain::post_stock::{StockStep, StockStop};

fn build_stopped(step: StockStep) -> Post {
    let mut post = build_post("Fresh beans.");
    post.product.title = "House Blend".to_string();
    post.stock_stop = Some(StockStop {
        step,
        ..StockStop::default()
    });
    post
}

#[test]
fn build_sold_mail() {
    let post = build_stopped(StockStep::Open);
    let now = read_moment("2026-12-25T23:00:00Z");
    let mail = build_letter("Northbeam").build_due_mail(&post, now);
    let mail = mail.expect("There is no email.");
    assert_eq!(mail.subject, "Northbeam: House Blend is sold out");
    let link = format!("https://kilat.test/publish/{}", post.id);
    for words in [
        "nobody saw it",
        "“Fresh beans”",
        "today at 6:00 PM",
        link.as_str(),
    ] {
        assert!(mail.text.contains(words), "{words} is not in {}", mail.text);
    }
    let message = build_phone_message(&post, "");
    assert_eq!(message.title, "House Blend is sold out");
    assert_eq!(message.path, format!("/publish/{}", post.id));
}

#[test]
fn build_stock_mail() {
    let post = Post {
        plan: None,
        ..build_stopped(StockStep::Back)
    };
    let mail = build_letter("").build_back_mail(&post);
    assert_eq!(mail.subject, "House Blend is back");
    let link = format!("https://kilat.test/publish/{}/places", post.id);
    assert!(mail.text.contains(&link), "{}", mail.text);
}
