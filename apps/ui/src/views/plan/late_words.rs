use crate::api::credit_types::LateBill;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanView;
use crate::api::work_types::OwnWork;
use crate::views::dates::format_date;
use crate::views::dates::format_recent_day;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::plan::plan_words::find_shown_plan;
use crate::views::plan::plan_words::format_bill;
use crate::views::plan::plan_words::format_plan_name;
use crate::views::plan::work_words::list_kept_rows;
use crate::views::plan::work_words::WordPair;

pub fn format_late_title(bill: &LateBill) -> String {
    let price = format_bill(bill.cents, &bill.currency);
    format!("Your bank did not accept the payment of {price}")
}

pub fn format_home_bill(bill: &LateBill, is_stopped: bool) -> WordPair {
    let price = format_bill(bill.cents, &bill.currency);
    let name = format_plan_name(bill.plan);
    let day = format_date(&bill.stops_at).unwrap_or_default();
    let line = if is_stopped {
        format!("{name} stopped on {day}. It starts again right after the payment")
    } else {
        format!("{name} works until {day}. Your new credits come after the payment")
    };
    [format!("Your payment of {price} did not work"), line]
}

pub fn format_late_line(bill: &LateBill) -> String {
    let card = bill.card_end.as_ref();
    let card = card.map_or_else(
        || "your card".to_string(),
        |end| format!("the card that ends in {end}"),
    );
    let day = format_recent_day(&bill.tried_at).map(|day| format!(" {day}"));
    let day = day.unwrap_or_default();
    format!("We tried {card}{day}. This can happen when a card is new or has a limit")
}

pub fn list_late_rows(bill: &LateBill, is_stopped: bool) -> Vec<WordPair> {
    let day = |moment: &str| format_date(moment).unwrap_or_default();
    let (stop, new) = (day(&bill.stops_at), format_count(bill.new_credits));
    let come = format!("The {new} new credits come right after the payment");
    if is_stopped {
        return vec![
            [
                format!("Your plan stopped on {stop}"),
                "It starts again right after the payment".to_string(),
            ],
            [
                "Your posts and saved ads stay".to_string(),
                "You can read and download them".to_string(),
            ],
        ];
    }
    let credits = format_noun_count(bill.credits_left, "credit");
    let verb = if bill.credits_left == 1 {
        "works"
    } else {
        "work"
    };
    let mut rows = vec![
        [
            "Your plan still works".to_string(),
            format!("All of it, until {stop}"),
        ],
        [format!("Your {credits} still {verb}"), come],
    ];
    if let Some(next) = &bill.next_try_at {
        rows.push([
            format!("We try again on {}", day(next)),
            "You do not need to do anything for this".to_string(),
        ]);
    }
    rows
}

pub fn format_late_cancel(plan: &PlanView, paid: &PaidPlan, bill: Option<&LateBill>) -> WordPair {
    let name = format_plan_name(find_shown_plan(plan.plan, paid));
    let money = bill.map_or_else(
        || "You pay nothing more".to_string(),
        |bill| {
            let price = format_bill(bill.cents, &bill.currency);
            format!("You do not pay the open bill of {price}")
        },
    );
    let end = if plan.is_over {
        "stopped already"
    } else {
        "stops today"
    };
    [format!("Cancel {name}?"), format!("{money}. {name} {end}")]
}

pub fn list_late_cancel(plan: &PlanView, work: &OwnWork) -> Vec<WordPair> {
    let mut rows = list_kept_rows(work, None);
    if plan.credits_left > 0 && !plan.is_over {
        let credits = format_noun_count(plan.credits_left, "credit");
        let verb = if plan.credits_left == 1 {
            "ends"
        } else {
            "end"
        };
        rows.push([
            format!("Your {credits} {verb} today"),
            "New posts need a plan".to_string(),
        ]);
    }
    rows
}

#[cfg(test)]
#[path = "late_words_tests.rs"]
mod tests;
