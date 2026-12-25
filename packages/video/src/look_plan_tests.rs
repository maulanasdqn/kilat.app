use super::*;

const SQUARE: PictureShape = PictureShape {
    width: 800,
    height: 800,
    edge: [250; 3],
};
const LONG: &str = "We roast each bag on Monday and send it on the same day";

fn build_row(words: &'static str, image_key: &'static str) -> SceneRow<'static> {
    SceneRow {
        words,
        image_key: Some(image_key),
        shape: Some(SQUARE),
    }
}

fn list_tops(looks: &[SceneLook]) -> Vec<u32> {
    let photos = looks.iter().filter_map(|look| look.photo);
    photos.map(|photo| photo.place.1).collect()
}

#[test]
fn hold_same_photo_still() {
    let rows = [
        build_row("Fresh", "one"),
        build_row(LONG, "one"),
        build_row("Fresh", "two"),
    ];
    let looks = build_looks(&rows, None);
    let tops = list_tops(&looks);
    assert_eq!(tops[0], tops[1]);
    assert!(tops[2] < tops[0]);
    for look in &looks {
        let photo = look.photo.expect("The photo is missing.");
        assert_eq!(look.rows[0].place.1 + PHOTO_GAP, photo.place.1);
        assert!(photo.place.1 + photo.size.1 <= 1920);
    }
}

#[test]
fn show_own_end() {
    let brand = FileBrand {
        name: "Northbeam".to_string(),
        address: None,
        color: None,
    };
    let rows = [build_row("Fresh", "one"), build_row("Try one bag", "one")];
    let looks = build_looks(&rows, Some(&brand));
    assert_eq!(looks[1].rows.len(), 2);
    assert_eq!(looks[1].photo.map(|photo| photo.size), Some((600, 600)));
    assert_eq!(build_looks(&rows[..1], Some(&brand))[0].rows.len(), 1);
}
