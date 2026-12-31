use super::{sort_by_brand_turn, MIX_WINDOW};

fn sort_names(names: &[&str]) -> Vec<String> {
    let rows: Vec<String> = names.iter().map(ToString::to_string).collect();
    let brand_of = |row: &String| row.chars().next().map(String::from).unwrap_or_default();
    sort_by_brand_turn(rows, brand_of)
}

#[test]
fn sort_large_brand() {
    let sorted = sort_names(&["a1", "a2", "a3", "a4", "b1", "c1", "a5", "b2", "b3"]);
    let expected = ["a1", "a2", "b1", "c1", "b2", "a3", "a4", "b3", "a5"];
    assert_eq!(sorted, expected);
}

#[test]
fn sort_single_brand() {
    assert_eq!(sort_names(&["a1", "a2", "a3"]), ["a1", "a2", "a3"]);
}

#[test]
fn sort_rows_after_window() {
    let mut names: Vec<String> = (0..MIX_WINDOW).map(|index| format!("a{index}")).collect();
    names.push("b-late".to_string());
    let rows: Vec<&str> = names.iter().map(String::as_str).collect();
    let sorted = sort_names(&rows);
    assert_eq!(sorted.last().map(String::as_str), Some("b-late"));
}
