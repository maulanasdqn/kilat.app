use super::*;

#[test]
fn format_times_of_phone() {
    let build = |time| format_half_day(time).unwrap_or_default();
    let times = ["00:05", "09:00", "12:30", "18:00", "23:59"].map(build);
    assert_eq!(
        times,
        ["12:05 AM", "9:00 AM", "12:30 PM", "6:00 PM", "11:59 PM"]
    );
    assert_eq!(format_half_day("soon"), None);
    assert_eq!(format_clock("18:00"), "18:00");
}
