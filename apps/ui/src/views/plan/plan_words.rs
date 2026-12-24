use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanView;
use crate::api::credit_types::WorkCredits;
use crate::api::credit_types::WorkKind;
use crate::views::dates::format_date;
use crate::views::format::format_noun_count;

const PERCENT: i64 = 100;

pub fn format_plan_name(plan: PlanKind) -> &'static str {
    match plan {
        PlanKind::Trial => "Free trial",
        PlanKind::Starter => "Starter",
        PlanKind::Pro => "Pro",
    }
}

pub fn format_plan_end(plan: &PlanView) -> String {
    let day = format_date(&plan.ends_at).unwrap_or_default();
    let verb = if plan.is_over { "ended" } else { "ends" };
    format!("It {verb} on {day}")
}

pub fn format_credits_left(credits: i64, posts: i64) -> String {
    let left = format!("{} left", format_noun_count(credits, "credit"));
    if posts == 0 {
        return left;
    }
    format!("{left}, about {}", format_noun_count(posts, "post"))
}

pub fn format_work_line(row: &WorkCredits) -> [String; 2] {
    let noun = match row.work {
        WorkKind::Post => "post",
        WorkKind::Video => "video",
    };
    [
        format_noun_count(row.count, noun),
        format_noun_count(row.credits, "credit"),
    ]
}

pub fn count_left_percent(plan: &PlanView) -> i64 {
    if plan.granted <= 0 {
        return 0;
    }
    (plan.credits_left * PERCENT / plan.granted).clamp(0, PERCENT)
}

#[cfg(test)]
#[path = "plan_words_tests.rs"]
mod tests;
