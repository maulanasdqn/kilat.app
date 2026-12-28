use super::*;

#[test]
fn show_large_top_later() {
    let mut work = HomeWork::default();
    assert!(!work.is_calm());
    work.has_items = Some(false);
    assert!(work.is_calm());
    work.has_video = true;
    assert!(!work.is_calm());
    work.has_video = false;
    work.open_bills = 1;
    assert!(!work.is_calm());
    work.open_bills = 0;
    work.has_cards = true;
    assert!(!work.is_calm());
    work.has_cards = false;
    work.has_items = Some(true);
    assert!(!work.is_calm());
}
