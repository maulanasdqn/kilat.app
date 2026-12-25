use chrono::{DateTime, Utc};
use chrono_tz::Tz;

use super::post_mail::build_subject;
use crate::domain::credit::PlanKind;
use crate::domain::late_bill::{LateBill, LatePlan, LateTurn};
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::plan_offer::format_money;
use crate::domain::post_plan::PostPlan;

const LAST_SUBJECT: &str = "your kilat plan stops tomorrow";
const CARD_REASON: &str = "This can happen when a card is new or has a limit";
const SAFE_LINE: &str = "The link opens kilat. We never ask for your card number in an email";

pub struct LateLetter<'a> {
    pub to: &'a str,
    pub link: &'a str,
    pub zone: Tz,
    pub brand: &'a str,
    pub plans: &'a [PostPlan],
}

fn get_plan_name(plan: PlanKind) -> &'static str {
    match plan {
        PlanKind::Trial => "your trial",
        PlanKind::Starter => "Starter",
        PlanKind::Pro => "Pro",
    }
}

fn format_posts(plans: &[PostPlan], now: DateTime<Utc>) -> Option<String> {
    let later = plans.iter().filter(|plan| plan.goes_out_at > now);
    let later: Vec<&PostPlan> = later.collect();
    let next = later.iter().min_by_key(|plan| plan.goes_out_at)?;
    let (day, time) = (next.build_local(now).day, next.format_clock());
    Some(match later.len() {
        1 => format!("Your planned post stays in the plan. It goes out {day} at {time}"),
        count => {
            format!("Your {count} planned posts stay in the plan. The next one is {day} at {time}")
        }
    })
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

    fn format_next_try(
        &self,
        (plan, bill): (&LatePlan, &LateBill),
        now: DateTime<Utc>,
    ) -> Option<String> {
        let is_open = |day: &DateTime<Utc>| *day > now && *day < plan.stops_at;
        let day = self.format_day(bill.next_try_at.filter(is_open)?);
        Some(format!(
            "We try the card again on {day}. If you called your bank, you can leave it like this"
        ))
    }

    fn write_first(&self, late: (&LatePlan, &LateBill), now: DateTime<Utc>) -> MailPage {
        let stops_at = self.format_day(late.0.stops_at);
        let rest = [
            format_posts(self.plans, now),
            self.format_next_try(late, now),
        ];
        MailPage::default()
            .add_part(MailPart::Title(format!(
                "Your plan still works until {stops_at}"
            )))
            .add_part(MailPart::Text(self.format_card(late)))
            .add_parts(rest.into_iter().flatten().map(MailPart::Text))
    }

    fn write_last(&self, (plan, bill): (&LatePlan, &LateBill)) -> MailPage {
        let name = get_plan_name(plan.subscription.plan);
        let stops_at = self.format_day(plan.stops_at);
        let amount = format_money(bill.cents, &bill.currency);
        let card = self.format_card((plan, bill));
        MailPage::default()
            .add_part(MailPart::Title(format!("Your plan stops on {stops_at}")))
            .add_part(MailPart::Text(
                "Your posts and your saved ads stay".to_string(),
            ))
            .add_part(MailPart::Text(format!(
                "The payment of {amount} for {name} did not work. {card}"
            )))
    }

    pub fn build_mail(
        &self,
        late: (&LatePlan, &LateBill),
        (turn, now): (LateTurn, DateTime<Utc>),
    ) -> Mail {
        let amount = format_money(late.1.cents, &late.1.currency);
        let (subject, page) = match turn {
            LateTurn::First => (
                format!("your bank did not accept the payment of {amount}"),
                self.write_first(late, now),
            ),
            LateTurn::Last => (LAST_SUBJECT.to_string(), self.write_last(late)),
        };
        let button = MailLink::new("Use a different card", self.link);
        page.add_part(MailPart::Button(button))
            .add_part(MailPart::End(SAFE_LINE.to_string()))
            .build_mail(self.to, &build_subject(self.brand, &subject))
    }
}

#[cfg(test)]
#[path = "late_mail_tests.rs"]
mod tests;
