use super::*;

#[test]
fn format_each_count() {
    assert_eq!(format_group_count(3, 3), "3");
    assert_eq!(format_group_count(1, 3), "1 of 3");
}
