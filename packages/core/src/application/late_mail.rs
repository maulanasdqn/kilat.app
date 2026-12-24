use chrono::{DateTime, Utc};
use chrono_tz::Tz;

use crate::domain::credit::PlanKind;
use crate::domain::late_bill::{LateBill, LatePlan, LateTurn};
use crate::domain::mail_port::Mail;

const FIRST_SUBJECT: &str = "Your bank did not accept the payment for kilat";
const LAST_SUBJECT: &str = "Your kilat plan stops tomorrow";
const CENTS: i64 = 100;

pub struct LateLetter<'a> {
    pub to: &'a str,
    pub link: &'a str,
    pub zone: Tz,
}

fn format_amount(bill: &LateBill) -> String {
    let (whole, rest) = (bill.cents / CENTS, bill.cents % CENTS);
    let amount = if rest == 0 {
        whole.to_string()
    } else {
        format!("{whole}.{rest:02}")
    };
    if bill.currency == "usd" {
        return format!("${amount}");
    }
    format!("{amount} {}", bill.currency.to_uppercase())
}

fn get_plan_name(plan: PlanKind) -> &'static str {
    match plan {
        PlanKind::Trial => "your trial",
        PlanKind::Starter => "Starter",
        PlanKind::Pro => "Pro",
    }
}

impl LateLetter<'_> {
    fn format_day(&self, moment: DateTime<Utc>) -> String {
        let local = moment.with_timezone(&self.zone);
        local.format("%B %-d").to_string()
    }

    pub fn build_mail(&self, (plan, bill): (&LatePlan, &LateBill), turn: LateTurn) -> Mail {
        let name = get_plan_name(plan.subscription.plan);
        let (amount, stop_day) = (format_amount(bill), self.format_day(plan.stops_at));
        let card = plan.subscription.card_end.as_ref();
        let card = card.map(|end| format!("We tried the card that ends in {end}.\n"));
        let next = bill.next_try_at.filter(|day| *day < plan.stops_at);
        let next = next.map(|day| format!("We try again on {}.\n", self.format_day(day)));
        let (subject, middle) = match turn {
            LateTurn::First => (
                FIRST_SUBJECT,
                format!(
                    "Your plan and your credits still work until {stop_day}.\n{}",
                    next.unwrap_or_default()
                ),
            ),
            LateTurn::Last => (
                LAST_SUBJECT,
                format!("Your plan stops on {stop_day}. Your posts and your saved ads stay.\n"),
            ),
        };
        let text = format!(
            "Your bank did not accept the payment of {amount} for {name}.\n{}\n{middle}\n\
             Use a different card, or try this card again:\n{}\n",
            card.unwrap_or_default(),
            self.link
        );
        Mail {
            to: self.to.to_string(),
            subject: subject.to_string(),
            text,
            stop_link: None,
        }
    }
}

#[cfg(test)]
#[path = "late_mail_tests.rs"]
mod tests;
