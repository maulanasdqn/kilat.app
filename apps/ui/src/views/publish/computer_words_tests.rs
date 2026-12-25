use serde_json::json;

use super::*;

fn build_post(first_line: &str, day: &str) -> Post {
    let post = json!({
        "id": "p1", "state": "ready", "problem": null, "used_at": null,
        "product": { "id": null, "title": "Our week", "price": null, "currency": "",
            "image_url": null, "image_key": null },
        "words": { "first_line": first_line, "text": "One", "last_line": "" },
        "claims": [], "changes_left": 0, "sentence_count": 1,
        "plan_time": { "date": "2026-12-25", "day": day, "time": "18:00", "zone_name": "Paris" },
    });
    serde_json::from_value(post).expect("The post is not valid.")
}

fn build_named(ends: &[&str]) -> Vec<NamedFile> {
    let paths: Vec<String> = (0..ends.len()).map(|place| format!("/{place}")).collect();
    let ends: Vec<String> = ends.iter().map(ToString::to_string).collect();
    build_files(&paths, (&ends, "northbeam-two-days"))
}

#[test]
fn build_name_of_file() {
    let post = build_post("Two days, it’s all we need", "today");
    assert_eq!(
        build_file_name("Northbeam Coffee", &post),
        "northbeam-two-days-its"
    );
    let empty = build_post("!!", "today");
    assert_eq!(build_file_name("", &empty), "one");
}

#[test]
fn build_names_with_ends() {
    let one = build_named(&["jpg"]);
    assert_eq!(one[0].1, "northbeam-two-days.jpg");
    assert_eq!(
        format_file_place(&one),
        "northbeam-two-days.jpg, in your downloads"
    );
    let two = build_named(&["png", ""]);
    assert_eq!(two[0].1, "northbeam-two-days-1.png");
    assert_eq!(two[1].1, "northbeam-two-days-2");
}

#[test]
fn format_kind_of_files() {
    assert_eq!(format_file_kind(&build_named(&["jpg"])), "the picture");
    assert_eq!(
        format_file_kind(&build_named(&["jpg", "png"])),
        "the 2 pictures"
    );
    let video = build_named(&["mp4"]);
    assert_eq!(format_file_kind(&video), "the video");
    assert!(has_video_file(&video));
}

#[test]
fn format_line_of_plan() {
    let near = format_planned_line(&build_post("Hi", "today"));
    assert_eq!(near, "Planned for today at 18:00");
    let far = format_planned_line(&build_post("Hi", "Friday, January 1"));
    assert_eq!(far, "Planned for Friday, January 1 at 18:00");
}

#[test]
fn find_site_of_places() {
    let places = [PostPlace::Instagram, PostPlace::X, PostPlace::Threads];
    for place in places {
        assert!(find_site(place).starts_with("https://"));
        assert!(format_first_step(place).ends_with(place.get_name()));
    }
    assert!(has_only_videos(PostPlace::Tiktok));
}
