use super::*;

#[test]
fn find_words_with_contrast() {
    let brown = Paint([0x7a, 0x4a, 0x20]);
    assert_eq!(brown.find_words_paint(), Paint::WHITE);
    assert_eq!(Paint([255, 204, 0]).find_words_paint(), Paint::BLACK);
    for light in 0..=255 {
        let back = Paint([light, 255 - light, light / 2]);
        let words = back.find_words_paint();
        assert!(back.find_contrast(words) >= GOOD_CONTRAST, "{back:?}");
    }
}

#[test]
fn format_colors() {
    let paint = Paint([0x7a, 0x4a, 0x20]);
    assert_eq!(paint.format_filter(), "0x7A4A20");
    assert_eq!(paint.format_subtitle(), "&H204A7A&");
}
