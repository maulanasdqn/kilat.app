use super::*;

#[test]
fn read_numbers_from_apps() {
    let rows = [
        ("0", 0),
        (" 2300 ", 2_300),
        ("2,300", 2_300),
        ("2.300", 2_300),
        ("1 204 300", 1_204_300),
        ("2.3K", 2_300),
        ("2,3k", 2_300),
        ("12K", 12_000),
        ("1.25M", 1_250_000),
    ];
    for (text, count) in rows {
        assert_eq!(parse_count(text), Some(count), "{text}");
    }
}

#[test]
fn reject_other_text() {
    let rows = [
        "",
        "many",
        "-3",
        "2.3",
        "1,20",
        "2300,000",
        "K",
        "1.2.3K",
        "99999999999999",
    ];
    for text in rows {
        assert_eq!(parse_count(text), None, "{text}");
    }
    assert_eq!(parse_field("  "), Ok(None));
    assert_eq!(parse_field("ten"), Err(EXAMPLE.to_string()));
}
