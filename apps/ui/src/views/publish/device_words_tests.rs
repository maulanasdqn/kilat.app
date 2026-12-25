use super::*;

#[test]
fn format_words_on_computer() {
    let rows = [
        ("Post it from this phone", "Post it now"),
        ("You post it from your phone", "You post it yourself"),
        (
            "This one goes to X from your phone",
            "This one goes to X, and you post it",
        ),
        ("Plan it", "Plan it"),
    ];
    for (phone, computer) in rows {
        assert_eq!(format_on_computer(phone), computer);
    }
}
