use super::*;

fn build_mail(text: &str) -> Mail {
    Mail {
        to: "sam@kilat.test".to_string(),
        subject: "Your post".to_string(),
        text: text.to_string(),
        html: None,
        stop_link: None,
        reply_to: None,
    }
}

#[test]
fn accept_known_pages() {
    let text = "See the post:\nhttps://kilat.test/publish/a1/planned?from=mail\n\n\
        Open kilat:\nhttp://localhost:8080";
    assert_eq!(find_unknown_link(&build_mail(text)), None);
}

#[test]
fn find_page_without_rule() {
    let text = "See the ads:\nhttps://kilat.test/explorer/ads";
    let mail = build_mail(text);
    assert_eq!(find_unknown_link(&mail), Some("/explorer/ads"));
}
