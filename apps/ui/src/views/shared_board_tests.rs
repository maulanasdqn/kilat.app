use super::*;

#[test]
fn format_question_names_brand() {
    assert_eq!(
        format_question("Northbeam Coffee"),
        "Northbeam Coffee wants to know which idea you like. You do not need an account"
    );
    assert_eq!(
        format_question(" "),
        "Which idea do you like? You do not need an account"
    );
}
