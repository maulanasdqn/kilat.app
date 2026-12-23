use super::*;

#[test]
fn launch_text_has_the_day_and_age() {
    let text = format_launch(Some("2026-03-03T10:00:00Z"), Some(95));
    assert_eq!(text.as_deref(), Some("Launched 2026-03-03 · 3mo ago"));
}

#[test]
fn launch_text_needs_a_day() {
    assert_eq!(format_launch(None, Some(3)), None);
    assert_eq!(
        format_launch(Some("2026-03-03"), None).as_deref(),
        Some("Launched 2026-03-03")
    );
}
