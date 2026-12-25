use super::*;

#[test]
fn format_other_posts() {
    assert_eq!(format_others(1), None);
    assert_eq!(format_others(0), None);
    let one = format_others(2);
    assert_eq!(one.as_deref(), Some("1 more post goes to WordPress"));
    let more = format_others(3);
    assert_eq!(more.as_deref(), Some("2 more posts go to WordPress"));
}
