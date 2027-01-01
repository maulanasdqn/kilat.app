use super::*;
use crate::domain::mail_links::find_unknown_link;

fn build_news(ad_count: i64) -> SearchNews {
    SearchNews {
        brand: "Glow".into(),
        visit: SearchVisit {
            word: "coffee & tea".into(),
            country: "US,GB".into(),
        },
        ad_count,
    }
}

#[test]
fn write_phone_message() {
    let message = build_news(12).build_message();
    let title = "Glow: your search for coffee & tea is ready";
    assert_eq!(message.title, title);
    assert_eq!(message.text, "We found 12 ads");
    let path = "/explorer/looking?word=coffee%20%26%20tea&country=US%2CGB";
    assert_eq!(message.path, path);
    assert_eq!(build_news(1).build_message().text, "We found 1 ad");
    assert_eq!(build_news(0).build_message().text, EMPTY_TEXT);
}

#[test]
fn write_search_mail() {
    let news = build_news(3);
    let link = format!("https://kilat.test{}", news.build_path());
    let mail = news.build_mail("a@example.com", &link);
    assert!(mail.text.contains(&link), "{}", mail.text);
    assert!(mail.text.contains("We found 3 ads"));
    assert_eq!(find_unknown_link(&mail), None);
}
