use chrono::TimeZone;

use super::*;

#[test]
fn show_last_day() {
    let removed_at = Utc.with_ymd_and_hms(2026, 12, 25, 23, 30, 0);
    let removed_at = removed_at.single().expect("The time is not valid.");
    assert_eq!(format_last_day(removed_at), "January 24");
    let last_night = Utc.with_ymd_and_hms(2027, 1, 24, 23, 59, 0);
    let last_night = last_night.single().expect("The time is not valid.");
    assert!(removed_at > find_oldest_removal(last_night));
    assert!(removed_at < find_oldest_removal(last_night + Duration::days(2)));
}
