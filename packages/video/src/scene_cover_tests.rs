use super::*;

#[test]
fn build_shade_below_words() {
    let shade = build_shade(1200);
    let alpha = |down: u32| u32::from(shade.get_pixel(0, down).0[3]);
    assert_eq!(shade.height(), 1920 - 780);
    assert_eq!((alpha(0), alpha(420)), (0, WORDS_SHADE));
    assert!(alpha(1139) > 235);
}

#[test]
fn build_round_corners() {
    let corners = build_corners(Paint([9, 8, 7]), 600);
    assert_eq!(corners.get_pixel(0, 0).0, [9, 8, 7, 255]);
    assert_eq!(corners.get_pixel(599, 599).0[3], 255);
    assert_eq!(corners.get_pixel(300, 0).0[3], 0);
    assert_eq!(corners.get_pixel(24, 24).0[3], 0);
}
