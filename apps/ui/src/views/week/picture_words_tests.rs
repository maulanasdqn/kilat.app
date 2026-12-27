use super::*;

#[test]
fn format_title_with_picture() {
    assert_eq!(format_picture_title(1), "1 idea waits for a picture");
    assert_eq!(format_picture_title(4), "4 ideas wait for a picture");
}
