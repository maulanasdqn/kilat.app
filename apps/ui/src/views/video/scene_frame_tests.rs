use super::*;

#[test]
fn format_place_of_photo() {
    let mut photo = LookPhoto {
        left: 0,
        top: 540,
        width: 1080,
        height: 1080,
        has_motion: true,
    };
    let style = "left: 0.000cqw; top: 50.000cqw; width: 100.000cqw; height: 100.000cqw";
    let motion = format_photo_style(photo);
    assert_eq!(motion, format!("{style}; border-radius: 0.000cqw"));
    photo.has_motion = false;
    assert!(format_photo_style(photo).ends_with("border-radius: 2.222cqw"));
}

#[test]
fn format_place_of_words() {
    let build = |place| LookRow {
        lines: vec!["Fresh".to_string()],
        size: 108,
        weight: 700,
        place,
        left: 108,
        top: 1380,
    };
    let left = format_row_style(&build(RowPlace::BottomLeft));
    assert!(left.starts_with("left: 10.000cqw; bottom: 50.000cqw; font-size: 10.000cqw"));
    let right = format_row_style(&build(RowPlace::BottomRight));
    assert!(right.starts_with("right: 90.000cqw; bottom: 50.000cqw; text-align: right"));
    let center = format_row_style(&build(RowPlace::TopCenter));
    assert!(center.contains("text-align: center"));
}
