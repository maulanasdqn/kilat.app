use super::*;

use serde_json::json;

fn build_page(counts: [i64; 5]) -> CustomerPage {
    let names = ["signed_up", "brand", "post", "planned", "paid"];
    let rows = names.into_iter().zip(counts);
    let steps: Vec<_> = rows
        .map(|(step, count)| json!({ "step": step, "count": count }))
        .collect();
    let page = json!({
        "month": "2024-11", "previous": "2024-10", "next": null, "has_open_trials": false,
        "steps": steps, "loss": { "step": "planned", "count": 13 }, "plans": 9,
        "plan_cents": 59_100, "currency": "usd", "posts": 240, "ai_dollars": 4.8,
    });
    serde_json::from_value(page).expect("The page was not read.")
}

#[test]
fn format_month_in_numbers() {
    let mut page = build_page([48, 39, 31, 22, 9]);
    assert_eq!(format_title(&page), "9 of 48 new people pay");
    let month = "They signed up in November 2024.";
    let ended = format!("{month} All their trials are over");
    assert_eq!(format_detail(&page), ended);
    page.has_open_trials = true;
    let open = format!("{month} Some trials still run");
    assert_eq!(format_detail(&page), open);
    assert_eq!(
        format_title(&build_page([5, 4, 3, 2, 1])),
        "1 of 5 new people pays"
    );
    let empty = build_page([0; 5]);
    assert_eq!(format_title(&empty), "Nobody signed up in November 2024");
    assert!(!has_new_people(&empty));
}

#[test]
fn format_money_of_month() {
    let mut page = build_page([48, 39, 31, 22, 9]);
    let rows = list_money_rows(&page);
    assert_eq!(rows[0], ("9 plans, each month".into(), "$591".into()));
    assert_eq!(rows[1], ("AI for 240 posts".into(), "$4.80".into()));
    page.ai_dollars = None;
    assert_eq!(list_money_rows(&page)[1].1, "Not saved");
    page.ai_dollars = Some(0.002);
    assert_eq!(list_money_rows(&page)[1].1, "Less than $0.01");
}

#[test]
fn format_each_loss() {
    let page = build_page([48, 39, 31, 22, 9]);
    let loss = page.loss.expect("The page has no loss.");
    let wanted = "13 people planned or posted, and then chose no plan";
    assert_eq!(format_loss(loss), wanted);
    assert_eq!(
        format_loss_title(loss.step),
        "The biggest loss is before the plan"
    );
    let one = StepCount {
        step: CustomerStep::SignedUp,
        count: 1,
    };
    let wanted = "1 person signed up, and then set up no brand";
    assert_eq!(format_loss(one), wanted);
    assert_eq!(format_list_label(1), "See this person");
    assert_eq!(build_percent(9, 48), 18);
}

#[test]
fn format_visits() {
    let mut person = LostCustomer {
        email: None,
        step: CustomerStep::Brand,
        seen_at: None,
    };
    assert_eq!(format_last_visit(&person), "Last visit not saved");
    person.seen_at = Some("2024-11-05T12:00:00Z".to_string());
    assert_eq!(format_last_visit(&person), "Last visit on November 5, 2024");
}
