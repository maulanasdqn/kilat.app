use super::format_back_reason;

#[test]
fn format_back_reason_line() {
    let line = format_back_reason(12, "not a day");
    assert_eq!(line, "Sold out for 12 days, back now");
    let line = format_back_reason(12, "2026-12-28T05:00:00Z");
    assert!(line.starts_with("Sold out for 12 days, back "));
}
