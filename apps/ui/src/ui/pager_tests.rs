use super::*;

fn build_details(page: u32, total: u32) -> Pagination {
    Pagination::new(page, 25, total)
}

#[test]
fn build_text_counts_shown() {
    assert_eq!(
        build_end_text(&build_details(2, 160), "ads"),
        "50 of 160 ads"
    );
}

#[test]
fn build_text_after_last() {
    assert_eq!(
        build_end_text(&build_details(7, 160), "products"),
        "All 160 products"
    );
}

#[test]
fn build_text_one_page() {
    assert_eq!(build_end_text(&build_details(1, 12), "shops"), "12 shops");
}

#[test]
fn build_text_shows_empty() {
    assert_eq!(build_end_text(&build_details(1, 0), "ads"), "No ads");
}

#[test]
fn find_next_before_last() {
    assert!(has_next_page(&build_details(6, 160)));
    assert!(!has_next_page(&build_details(7, 160)));
}

#[test]
fn build_total_counts_all() {
    assert_eq!(build_total_text(&build_details(2, 160), "ads"), "160 ads");
}

#[test]
fn build_total_one_row() {
    assert_eq!(build_total_text(&build_details(1, 1), "ads"), "1 ad");
}
