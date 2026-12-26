use super::*;

#[test]
fn validate_email_shape() {
    let read = |text: &str| validate_launch_email(text).ok();
    assert_eq!(read(" ana@example.com "), Some("ana@example.com".into()));
    for text in [
        "",
        "ana",
        "ana@example",
        "@example.com",
        "ana@.com",
        "a b@example.com",
    ] {
        assert_eq!(read(text), None, "{text}");
    }
}

#[test]
fn format_total_and_sources() {
    let build = |source: Option<&str>, count| LaunchSource {
        source: source.map(ToString::to_string),
        count,
    };
    let rows = [build(Some("google"), 3), build(None, 1)];
    assert_eq!(format_launch_total(&rows), "4 people left an email");
    assert_eq!(format_launch_total(&rows[1..]), "1 person left an email");
    assert_eq!(format_launch_total(&[]), "Nobody left an email yet");
    let lines: Vec<String> = rows.iter().map(format_launch_source).collect();
    assert_eq!(lines, ["google: 3", "No source: 1"]);
}
