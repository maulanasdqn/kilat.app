use super::*;

fn build_row(turn: i64, quiet_days: Option<i64>) -> EmailRow {
    EmailRow {
        card_id: "a".to_string(),
        title: "Fern Hotel".to_string(),
        turn,
        subject: None,
        value: Some(360_000),
        quiet_days,
    }
}

#[test]
fn format_each_row() {
    let format = |turn, days| format_row_detail(&build_row(turn, days), "USD");
    assert_eq!(format(1, None), "First email, $3,600");
    assert_eq!(format(2, Some(6)), "Second email, no answer for 6 days");
    assert_eq!(format(3, Some(1)), "Third email, no answer for 1 day");
    let row = EmailRow {
        value: None,
        ..build_row(1, None)
    };
    assert_eq!(format_row_detail(&row, "USD"), "First email");
}

#[test]
fn format_some_names() {
    let names: Vec<String> = ["Oak", "Pine", "Elm", "Fern"].map(String::from).to_vec();
    assert_eq!(format_names(&names[..1]), "Oak");
    assert_eq!(format_names(&names[..2]), "Oak and Pine");
    assert_eq!(format_names(&names[..3]), "Oak, Pine and 1 more");
    assert_eq!(format_names(&names), "Oak, Pine and 2 more");
}

#[test]
fn format_title_count() {
    assert_eq!(format_list_title(1), "1 email waits for you");
    assert_eq!(format_list_title(2), "2 emails wait for you");
}
