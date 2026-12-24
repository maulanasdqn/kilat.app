use chrono::{DateTime, Utc};
use chrono_tz::Tz;

use super::post_mail::build_subject;
use crate::domain::credit::PlanKind;
use crate::domain::late_bill::{LateBill, LatePlan, LateTurn};
use crate::domain::mail_port::Mail;
use crate::domain::post_plan::PostPlan;

const LAST_SUBJECT: &str = "your kilat plan stops tomorrow";
const CARD_REASON: &str = "This can happen when a card is new or has a limit.";
const SAFE_LINE: &str = "The link opens kilat. We never ask for your card number in an email.";
const CENTS: i64 = 100;

pub struct LateLetter<'a> {
    pub to: &'a str,
    pub link: &'a str,
    pub zone: Tz,
    pub brand: &'a str,
    pub plans: &'a [PostPlan],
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

fn format_posts(plans: &[PostPlan], now: DateTime<Utc>) -> String {
    let later = plans.iter().filter(|plan| plan.goes_out_at > now);
    let later: Vec<&PostPlan> = later.collect();
    let Some(next) = later.iter().min_by_key(|plan| plan.goes_out_at) else {
        return String::new();
    };
    let (day, time) = (next.build_local(now).day, next.format_clock());
    match later.len() {
        1 => format!("Your planned post stays in the plan. It goes out {day} at {time}.\n\n"),
        count => format!(
            "Your {count} planned posts stay in the plan. The next one is {day} at {time}.\n\n"
        ),
    }
}

impl LateLetter<'_> {
    fn format_day(&self, moment: DateTime<Utc>) -> String {
        let local = moment.with_timezone(&self.zone);
        local.format("%B %-d").to_string()
    }

    fn format_card(&self, (plan, bill): (&LatePlan, &LateBill)) -> String {
        let card = plan.subscription.card_end.as_ref();
        let card = card.map_or_else(
            || "your card".to_string(),
            |end| format!("the card that ends in {end}"),
        );
        let day = self.format_day(bill.created_at);
        format!("We tried {card} on {day}. {CARD_REASON}")
    }

    fn write_first(&self, (plan, bill): (&LatePlan, &LateBill), now: DateTime<Utc>) -> String {
        let next = bill
            .next_try_at
            .filter(|day| *day > now && *day < plan.stops_at);
        let next = next.map(|day| {
            let day = self.format_day(day);
            format!(
                "We try the card again on {day}. If you called your bank, you can leave it like this.\n\n"
            )
        });
        format!(
            "Your plan still works until {}.\n\n{}\n\n{}{}",
            self.format_day(plan.stops_at),
            self.format_card((plan, bill)),
            format_posts(self.plans, now),
            next.unwrap_or_default()
        )
    }

    fn write_last(&self, (plan, bill): (&LatePlan, &LateBill)) -> String {
        let name = get_plan_name(plan.subscription.plan);
        format!(
            "Your plan stops on {}. Your posts and your saved ads stay.\n\n\
             The payment of {} for {name} did not work. {}\n\n",
            self.format_day(plan.stops_at),
            format_amount(bill),
            self.format_card((plan, bill))
        )
    }

    pub fn build_mail(
        &self,
        late: (&LatePlan, &LateBill),
        (turn, now): (LateTurn, DateTime<Utc>),
    ) -> Mail {
        let amount = format_amount(late.1);
        let (subject, words) = match turn {
            LateTurn::First => (
                format!("your bank did not accept the payment of {amount}"),
                self.write_first(late, now),
            ),
            LateTurn::Last => (LAST_SUBJECT.to_string(), self.write_last(late)),
        };
        let link = self.link;
        Mail {
            to: self.to.to_string(),
            subject: build_subject(self.brand, &subject),
            text: format!("{words}Use a different card:\n{link}\n\n{SAFE_LINE}\n"),
            stop_link: None,
        }
    }
}

#[cfg(test)]
#[path = "late_mail_tests.rs"]
mod tests;
