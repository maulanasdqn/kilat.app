use super::*;

const PAGE: &str = include_str!("../api/samples/rival.json");

fn build_page() -> RivalPage {
    serde_json::from_str(PAGE).expect("The page is not valid.")
}

#[test]
fn show_new_part() {
    let mut page = build_page();
    assert_eq!(format_new_title(&page), "They started 3 ads this week");
    let line = Some("All of them say “gift”".to_string());
    assert_eq!(format_shared_word(&page.ads.new), line);
    page.ads.new.count = 5;
    let line = Some("3 of them say “gift”".to_string());
    assert_eq!(format_shared_word(&page.ads.new), line);
}

#[test]
fn show_look_without_news() {
    let mut page = build_page();
    page.ads.new.count = 0;
    page.look.state = NewsState::Quiet;
    assert_eq!(format_new_title(&page), "No new ads this week");
    page.look.state = NewsState::Failed;
    page.look.failed_since = Some("2026-12-22T03:00:00Z".to_string());
    assert_eq!(format_new_title(&page), "We could not look for new ads");
    let line = format_rival_look(&page.look);
    assert!(line.contains("since December 22, 2026"));
    page.total = 0;
    page.look.state = NewsState::Looking;
    let title = "This takes a few minutes at most";
    assert_eq!(format_new_title(&page), title);
    page.look.state = NewsState::Waiting;
    assert_eq!(format_new_title(&page), "We found no ad from them yet");
}

#[test]
fn show_long_part() {
    let mut page = build_page();
    let line = "2 of their 6 ads run for more than 60 days";
    assert_eq!(format_long_detail(&page), line);
    page.ads.long.count = 1;
    let line = "1 of their 6 ads runs for more than 60 days";
    assert_eq!(format_long_detail(&page), line);
    page.has_all_ads = false;
    let line = "1 ad did not stop for more than 60 days";
    assert_eq!(format_long_detail(&page), line);
    assert_eq!(format_run_days(&page.ads.long.ads[0]), "94 days");
    let line = "They lowered the price of 12 products";
    assert_eq!(format_drop_title(12), line);
}
