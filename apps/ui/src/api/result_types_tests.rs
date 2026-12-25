use super::*;

const PAGE: &str = include_str!("samples/result_page.json");

#[test]
fn read_result_page() {
    let page: ResultPage = serde_json::from_str(PAGE).expect("The page did not load.");
    assert_eq!((page.count, page.sums.views.change), (2, Some(4_420)));
    let numbers = page.rows[0].numbers.expect("The numbers are not there.");
    assert_eq!((numbers.views, numbers.shares), (4_820, None));
    assert_eq!(page.rows[1].numbers, None);
}
