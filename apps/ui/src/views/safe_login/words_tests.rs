use super::*;

fn build_step(started_at: Option<&str>, spare_codes: i64) -> SecondStep {
    SecondStep {
        is_open: true,
        started_at: started_at.map(str::to_string),
        spare_codes,
        has_key: false,
        is_lost: false,
    }
}

fn build_device(name: Option<&str>, is_this: bool) -> Device {
    Device {
        id: "a1".to_string(),
        name: name.map(str::to_string),
        is_this,
        seen_at: "2020-12-03T10:00:00Z".to_string(),
    }
}

#[test]
fn read_digits_of_code() {
    assert_eq!(read_digits(" 123 456 "), "123456");
    assert_eq!(read_digits("1234567"), "123456");
    assert_eq!(read_digits("k7mp"), "7");
    assert!(is_full("123456") && !is_full("12345"));
}

#[test]
fn write_row_of_step() {
    let day = Some("2020-12-03T10:00:00Z");
    for (step, text) in [
        (
            build_step(None, 0),
            "Off. A code from your phone keeps others out",
        ),
        (
            build_step(day, 8),
            "On. A new device needs a code from your phone",
        ),
        (
            build_step(day, 2),
            "On. Only 2 backup codes left. Get new ones",
        ),
        (
            build_step(day, 1),
            "On. Only 1 backup code left. Get new ones",
        ),
        (
            build_step(day, 0),
            "On. You have no backup codes left. Get new ones",
        ),
    ] {
        assert_eq!(format_step_row(&step), text);
    }
    let start = format_step_start(&build_step(day, 8));
    assert!(start.starts_with("On since December 3, 2020. A new device"));
}

#[test]
fn write_words_of_devices() {
    let own = build_device(Some("iPhone, Safari"), true);
    assert_eq!(format_device_use(&own), "This phone");
    let computer = build_device(Some("Mac, Chrome"), true);
    assert_eq!(format_device_use(&computer), "This device");
    let old = build_device(None, false);
    assert_eq!(format_device_name(&old), "A device from before");
    assert_eq!(format_device_use(&old), "Used on December 3, 2020");
    assert_eq!(format_device_count(1), "You are logged in only here");
    assert_eq!(format_device_count(3), "You are logged in on 3");
    assert_eq!(format_others(2), "Log out the 2 others");
}
