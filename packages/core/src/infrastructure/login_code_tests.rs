use chrono::DateTime;

use super::*;

const KEY: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

fn read_time(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).expect("The test time is valid.")
}

#[test]
fn build_codes_of_standard() {
    for (seconds, code) in [
        (59, "287082"),
        (1_111_111_109, "081804"),
        (1_111_111_111, "050471"),
        (1_234_567_890, "005924"),
        (2_000_000_000, "279037"),
        (20_000_000_000, "353130"),
    ] {
        let built = build_code_at(KEY, read_time(seconds));
        assert_eq!(built.as_deref(), Some(code), "{seconds}");
    }
}

#[test]
fn write_letters_of_standard() {
    assert_eq!(write_letters(b"12345678901234567890"), KEY);
    assert_eq!(write_letters(b"foob"), "MZXW6YQ");
    assert_eq!(read_letters(KEY), Some(b"12345678901234567890".to_vec()));
    assert_eq!(read_letters("not a key"), None);
    assert_eq!(build_code_key().len(), 32);
    assert_ne!(build_code_key(), build_code_key());
}

#[test]
fn find_turn_near_now() {
    let code = "287082";
    assert_eq!(find_code_turn(KEY, code, read_time(59)), Some(1));
    assert_eq!(find_code_turn(KEY, code, read_time(60)), Some(1));
    assert_eq!(find_code_turn(KEY, code, read_time(29)), Some(1));
    assert_eq!(find_code_turn(KEY, code, read_time(90)), None);
    assert_eq!(find_code_turn(KEY, "287083", read_time(59)), None);
    assert_eq!(find_code_turn(KEY, "", read_time(59)), None);
}
