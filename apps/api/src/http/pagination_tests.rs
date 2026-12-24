use super::*;

#[test]
fn compute_total_pages() {
    let meta = PaginationMeta::new(1, 20, 55);
    assert_eq!(meta.total_pages, 3);
}

#[test]
fn compute_pages_exact_division() {
    let meta = PaginationMeta::new(1, 10, 30);
    assert_eq!(meta.total_pages, 3);
}

#[test]
fn compute_zero_total_pages() {
    let meta = PaginationMeta::new(1, 20, 0);
    assert_eq!(meta.total_pages, 0);
}

#[test]
fn build_response_json() {
    let response = PaginatedResponse::new(vec![1, 2, 3], PaginationMeta::new(1, 20, 3));
    let json = serde_json::to_value(&response).unwrap();
    assert_eq!(json["data"], serde_json::json!([1, 2, 3]));
    assert_eq!(json["pagination"]["page"], 1);
    assert_eq!(json["pagination"]["total"], 3);
    assert_eq!(json["pagination"]["total_pages"], 1);
}
