use super::*;

fn build_details(page: i64, total: i64) -> Pagination {
    Pagination {
        page,
        per_page: 25,
        total,
        total_pages: (total + 24) / 25,
    }
}

#[test]
fn page_slots_show_all_short_lists() {
    let slots = build_page_slots(2, 4);
    let expected: Vec<PageSlot> = (1..=4).map(PageSlot::Number).collect();
    assert_eq!(slots, expected);
}

#[test]
fn page_slots_put_gaps_around_the_middle() {
    let slots = build_page_slots(6, 12);
    let expected = vec![
        PageSlot::Number(1),
        PageSlot::Gap,
        PageSlot::Number(5),
        PageSlot::Number(6),
        PageSlot::Number(7),
        PageSlot::Gap,
        PageSlot::Number(12),
    ];
    assert_eq!(slots, expected);
}

#[test]
fn page_slots_fill_a_gap_of_one_page() {
    let slots = build_page_slots(4, 10);
    assert_eq!(slots[..5], (1..=5).map(PageSlot::Number).collect::<Vec<_>>()[..]);
}

#[test]
fn range_text_counts_the_last_page() {
    assert_eq!(build_range_text(&build_details(7, 160), "products"), "151–160 of 160 products");
}

#[test]
fn range_text_reports_an_empty_list() {
    assert_eq!(build_range_text(&build_details(1, 0), "ads"), "No ads");
}
