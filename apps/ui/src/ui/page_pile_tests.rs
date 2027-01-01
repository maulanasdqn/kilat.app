use super::*;

fn build_rows() -> PageRows<i64> {
    let mut rows = PageRows::new();
    add_page_rows(&mut rows, 1, vec![1, 2]);
    add_page_rows(&mut rows, 2, vec![3, 4]);
    rows
}

#[test]
fn build_rows_after_earlier() {
    assert_eq!(build_pile_rows(&build_rows(), 3, &[5]), vec![1, 2, 3, 4, 5]);
}

#[test]
fn build_rows_skip_later() {
    assert_eq!(build_pile_rows(&build_rows(), 2, &[9]), vec![1, 2, 9]);
}

#[test]
fn build_first_page_alone() {
    assert_eq!(build_pile_rows(&build_rows(), 1, &[7]), vec![7]);
}

#[test]
fn add_first_page_clears() {
    let mut rows = build_rows();
    add_page_rows(&mut rows, 1, vec![8]);
    assert_eq!(build_pile_rows(&rows, 2, &[]), vec![8]);
}
