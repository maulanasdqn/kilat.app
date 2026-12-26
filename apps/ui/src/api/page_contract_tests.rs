use paginator_rs::PaginatorResponse;
use paginator_rs::PaginatorResponseMeta;

use super::Page;

fn read_page(response: &PaginatorResponse<i64>) -> Page<i64> {
    let text = serde_json::to_string(response).expect("The paginator reply must turn into JSON");
    serde_json::from_str(&text).expect("The page must read the paginator reply")
}

#[test]
fn read_paginator_reply() {
    let response = PaginatorResponse {
        data: vec![1, 2, 3],
        meta: PaginatorResponseMeta::new(2, 3, 9),
    };
    let page = read_page(&response);
    assert_eq!(page.data, vec![1, 2, 3]);
    assert_eq!(page.meta.page, 2);
    assert_eq!(page.meta.per_page, 3);
    assert_eq!(page.meta.total, 9);
    assert_eq!(page.meta.total_pages, 3);
    assert!(page.meta.has_next);
    assert!(page.meta.has_prev);
}

#[test]
fn read_reply_without_total() {
    let response = PaginatorResponse {
        data: vec![1],
        meta: PaginatorResponseMeta::new_without_total(1, 20, true),
    };
    let page = read_page(&response);
    assert_eq!(page.meta.total, 0);
    assert!(page.meta.has_next);
}
