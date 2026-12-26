use super::*;

#[test]
fn write_list_by_letter() {
    let saved = vec!["cheap".to_string(), "politics".to_string()];
    let shown = format_left_out(&saved, &saved);
    assert_eq!(shown, "cheap, politics");
    for text in ["cheap, politics,", "cheap, politics, ", "cheap,, ", ","] {
        assert_eq!(format_left_out(&split_left_out(text), &saved), text);
    }
    assert!(split_left_out("").is_empty());
}
