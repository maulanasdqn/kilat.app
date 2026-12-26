use super::*;

fn count(page: i64, per_page: i64, total: i64) -> PageCount {
    PageCount {
        page,
        per_page,
        total,
    }
}

#[test]
fn compute_total_pages() {
    let meta = build_page_meta(count(1, 20, 55));
    assert_eq!(meta.total_pages, Some(3));
    assert!(meta.has_next);
    assert!(!meta.has_prev);
}

#[test]
fn compute_pages_exact_division() {
    let meta = build_page_meta(count(3, 10, 30));
    assert_eq!(meta.total_pages, Some(3));
    assert!(!meta.has_next);
    assert!(meta.has_prev);
}

#[test]
fn compute_zero_total_pages() {
    let meta = build_page_meta(count(1, 20, 0));
    assert_eq!(meta.total, Some(0));
    assert!(!meta.has_next);
}

#[test]
fn build_meta_from_negatives() {
    let meta = build_page_meta(count(-1, 20, -5));
    assert_eq!(meta.page, 0);
    assert_eq!(meta.total, Some(0));
}

#[test]
fn build_response_json() {
    let reply = build_page_reply(vec![1, 2, 3], count(1, 20, 3));
    let json = serde_json::to_value(&reply.0).unwrap();
    assert_eq!(json["data"], serde_json::json!([1, 2, 3]));
    assert_eq!(json["meta"]["page"], 1);
    assert_eq!(json["meta"]["total"], 3);
    assert_eq!(json["meta"]["total_pages"], 1);
}
