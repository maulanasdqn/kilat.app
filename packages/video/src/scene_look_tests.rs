use super::*;

fn build_picture(width: u32, height: u32) -> PlainPicture {
    PlainPicture {
        bytes: Vec::new(),
        width,
        height,
        edge: [250, 250, 250],
    }
}

fn build_brand() -> FileBrand {
    FileBrand {
        name: "Northbeam Coffee".to_string(),
        address: Some("northbeam.example".to_string()),
        color: Some([0x7a, 0x4a, 0x20]),
    }
}

#[test]
fn show_square_photo() {
    for words in [
        "Fresh",
        "Your coffee is roasted this Monday",
        &"Fresh beans ".repeat(16),
    ] {
        let look = SceneLook::build(words, Some(&build_picture(800, 800)), (None, true));
        let photo = look.photo.expect("The photo is missing.");
        let row = &look.rows[0];
        assert_eq!(photo.size, (1080, 1080));
        assert_eq!(row.place.1 + PHOTO_GAP, photo.place.1);
        assert!(row.place.1 - row.block.find_height() >= TOP, "{words}");
        assert_eq!((look.back, look.paint), (Paint([250; 3]), Paint::BLACK));
    }
}

#[test]
fn show_tall_photo() {
    let look = SceneLook::build("Fresh", Some(&build_picture(900, 1600)), (None, false));
    let photo = look.photo.expect("The photo is missing.");
    assert_eq!(photo.size, (FRAME_WIDTH, FRAME_HEIGHT));
    assert_eq!(look.rows[0].place, (SIDE, BOTTOM));
    assert_eq!(look.cover, Some(Cover::Shade { words_top: 1415 }));
    let look = SceneLook::build("Fresh", Some(&build_picture(900, 200)), (None, false));
    assert_eq!(look.photo.map(|photo| photo.size), Some((1080, 240)));
}

#[test]
fn show_brand_at_end() {
    let brand = build_brand();
    let words = "Try one bag today and tell us how it tastes at home";
    for picture in [Some(build_picture(900, 900)), None] {
        let look = SceneLook::build(words, picture.as_ref(), (Some(&brand), true));
        assert_eq!(look.back, Paint([0x7a, 0x4a, 0x20]));
        assert_eq!(look.rows.len(), 3);
        assert_eq!(look.photo.is_some(), picture.is_some());
        let last = &look.rows[2];
        assert_eq!(last.block.lines, ["northbeam.example"]);
        assert!(last.place.1 + last.block.find_height() <= BOTTOM);
        let first = look
            .photo
            .map_or(look.rows[0].place.1, |photo| photo.place.1);
        assert!(first >= TOP);
    }
}

#[test]
fn show_words_without_photo() {
    let look = SceneLook::build("Fresh", None, (None, true));
    assert_eq!((look.back, look.photo), (Paint::DARK, None));
    assert_eq!(look.rows[0].anchor, Anchor::MiddleLeft);
    let look = SceneLook::build("\u{0642}\u{0647}", None, (None, false));
    assert_eq!(look.rows[0].anchor, Anchor::MiddleRight);
    assert_eq!(look.rows[0].place.0, FRAME_WIDTH - SIDE);
}
