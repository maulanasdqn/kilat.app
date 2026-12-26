use super::*;

fn build_rows(count: usize) -> Vec<PostPicture> {
    let rows = (0..count).map(|place| PostPicture {
        image_key: format!("images/{place}"),
        image_url: Some(format!("https://cdn.example/{place}.jpg")),
    });
    rows.collect()
}

fn list_keys(chosen: Option<&str>) -> Vec<String> {
    let shown = list_first_pictures(&build_rows(9), chosen).into_iter();
    shown.map(|row| row.image_key).collect()
}

#[test]
fn show_chosen_picture() {
    let first = ["images/0", "images/1", "images/2"];
    assert_eq!(list_keys(None), first);
    assert_eq!(list_keys(Some("images/1")), first);
    let shown = list_keys(Some("images/7"));
    assert_eq!(shown, ["images/0", "images/1", "images/7"]);
    assert_eq!(list_first_pictures(&build_rows(2), None).len(), 2);
}

#[test]
fn format_line_of_website() {
    let subject = BrandSubject {
        website: "northbeam.example".to_string(),
        ..BrandSubject::default()
    };
    let line = format_picture_line(&subject, false);
    assert_eq!(line, "We found these on northbeam.example");
    let line = format_picture_line(&subject, true);
    assert_eq!(
        line,
        "Your own pictures, and pictures from northbeam.example"
    );
}
