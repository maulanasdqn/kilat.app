use crate::api::customer_types::CustomerPage;
use crate::api::customer_types::CustomerStep;
use crate::api::customer_types::LostCustomer;
use crate::api::customer_types::StepCount;
use crate::views::dates::format_date;
use crate::views::dates::format_month;
use crate::views::dates::format_recent_day;
use crate::views::format::format_noun_count;
use crate::views::plan::format_bill;

const SMALLEST_SUM: f64 = 0.01;
const OLD_VISIT: &str = "Last visit not saved";

pub fn format_month_name(month: &str) -> String {
    format_month(&format!("{month}-01")).unwrap_or_else(|| month.to_string())
}

fn count_step(page: &CustomerPage, step: CustomerStep) -> i64 {
    let found = page.steps.iter().find(|row| row.step == step);
    found.map_or(0, |row| row.count)
}

pub fn has_new_people(page: &CustomerPage) -> bool {
    count_step(page, CustomerStep::SignedUp) > 0
}

pub fn format_title(page: &CustomerPage) -> String {
    let (all, paid) = (
        count_step(page, CustomerStep::SignedUp),
        count_step(page, CustomerStep::Paid),
    );
    match (all, paid) {
        (0, _) => format!("Nobody signed up in {}", format_month_name(&page.month)),
        (1, 0) => "The new person does not pay".to_string(),
        (1, _) => "The new person pays".to_string(),
        (_, 1) => format!("1 of {all} new people pays"),
        _ => format!("{paid} of {all} new people pay"),
    }
}

pub fn format_detail(page: &CustomerPage) -> String {
    let month = format_month_name(&page.month);
    if page.has_open_trials {
        return format!("They signed up in {month}. Some trials still run");
    }
    format!("They signed up in {month}. All their trials are over")
}

pub fn format_step(step: CustomerStep) -> &'static str {
    match step {
        CustomerStep::SignedUp => "Signed up",
        CustomerStep::Brand => "Set up a brand",
        CustomerStep::Post => "Made a post",
        CustomerStep::Planned => "Planned or posted it",
        CustomerStep::Paid => "Chose a plan",
    }
}

pub fn build_percent(count: i64, all: i64) -> i64 {
    count * 100 / all.max(1)
}

pub fn format_loss_title(step: CustomerStep) -> &'static str {
    match step {
        CustomerStep::SignedUp => "The biggest loss is before the brand",
        CustomerStep::Brand => "The biggest loss is before the first post",
        CustomerStep::Post => "The biggest loss is before people plan a post",
        CustomerStep::Planned | CustomerStep::Paid => "The biggest loss is before the plan",
    }
}

fn format_people(count: i64) -> String {
    if count == 1 {
        return "1 person".to_string();
    }
    format!("{count} people")
}

pub fn format_loss(loss: StepCount) -> String {
    let people = format_people(loss.count);
    let end = match loss.step {
        CustomerStep::SignedUp => "signed up, and then set up no brand",
        CustomerStep::Brand => "set up a brand, and then made no post",
        CustomerStep::Post => "made a post, and then did not plan or post it",
        CustomerStep::Planned | CustomerStep::Paid => "planned or posted, and then chose no plan",
    };
    format!("{people} {end}")
}

pub fn format_list_label(count: i64) -> String {
    if count == 1 {
        return "See this person".to_string();
    }
    format!("See these {count} people")
}

pub fn list_money_rows(page: &CustomerPage) -> [(String, String); 2] {
    let plans = format!("{}, each month", format_noun_count(page.plans, "plan"));
    let posts = format!("AI for {}", format_noun_count(page.posts, "post"));
    [
        (plans, format_bill(page.plan_cents, &page.currency)),
        (posts, format_ai_sum(page.ai_dollars)),
    ]
}

fn format_ai_sum(dollars: Option<f64>) -> String {
    match dollars {
        None => "Not saved".to_string(),
        Some(sum) if sum < SMALLEST_SUM => "Less than $0.01".to_string(),
        Some(sum) => format!("${sum:.2}"),
    }
}

pub fn format_last_visit(person: &LostCustomer) -> String {
    let Some(time) = person.seen_at.as_deref() else {
        return OLD_VISIT.to_string();
    };
    let day = format_recent_day(time);
    let day = day.or_else(|| format_date(time).map(|day| format!("on {day}")));
    day.map_or_else(|| OLD_VISIT.to_string(), |day| format!("Last visit {day}"))
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
