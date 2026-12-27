use super::*;
use crate::api::credit_types::PlanKind;

fn build_bill() -> LateBill {
    LateBill {
        plan: PlanKind::Starter,
        cents: 4_900,
        currency: "usd".to_string(),
        card_end: Some("4242".to_string()),
        tried_at: "2027-01-26T12:00:00Z".to_string(),
        next_try_at: Some("2027-01-29T12:00:00Z".to_string()),
        stops_at: "2027-02-02T12:00:00Z".to_string(),
        credits_left: 148,
        new_credits: 2_000,
        url: None,
    }
}

#[test]
fn show_late_words() {
    let mut bill = build_bill();
    assert_eq!(
        format_late_title(&bill),
        "Your bank did not accept the payment of $49"
    );
    let line = format_late_line(&bill);
    assert!(line.starts_with("We tried the card that ends in 4242"));
    bill.card_end = None;
    assert!(format_late_line(&bill).starts_with("We tried your card"));
}

#[test]
fn show_bill_on_home() {
    let bill = build_bill();
    let [title, line] = format_home_bill(&bill, false);
    assert_eq!(title, "Your payment of $49 did not work");
    let works = "Starter works until February 2, 2027. Your new credits come after the payment";
    assert_eq!(line, works);
    let [_, line] = format_home_bill(&bill, true);
    assert!(line.starts_with("Starter stopped on February 2, 2027. It starts again"));
}

#[test]
fn list_bill_rows() {
    let mut bill = build_bill();
    let rows = list_late_rows(&bill, false);
    assert_eq!(rows[0][1], "All of it, until February 2, 2027");
    assert_eq!(rows[1][0], "Your 148 credits still work");
    assert_eq!(rows[2][0], "We try again on January 29, 2027");
    bill.next_try_at = None;
    assert_eq!(list_late_rows(&bill, false).len(), 2);
    let rows = list_late_rows(&bill, true);
    assert_eq!(rows[0][0], "Your plan stopped on February 2, 2027");
}
