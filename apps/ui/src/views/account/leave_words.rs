use crate::api::client::ApiError;
use crate::api::left_account::Leaving;
use crate::api::left_account::LeavingPlan;
use crate::api::left_account::LeftAccount;
use crate::views::account::attempt::Problem;
use crate::views::format::format_noun_count;

const SERVER_SILENT: u16 = 502;

pub type WordPair = [String; 2];

pub fn list_leave_rows(leaving: &Leaving) -> Vec<WordPair> {
    let mut rows = Vec::new();
    if leaving.plan.is_some() {
        rows.push(["Your plan".to_string(), "Stops today".to_string()]);
    }
    if leaving.planned > 0 {
        let posts = format_noun_count(leaving.planned, "planned post");
        rows.push([posts, "Will not go out".to_string()]);
    }
    if leaving.other_people > 0 {
        let people = format_people(leaving.other_people);
        rows.push([people, "Cannot log in".to_string()]);
    }
    rows.push(["Our emails".to_string(), "Stop today".to_string()]);
    rows
}

fn format_people(count: i64) -> String {
    if count == 1 {
        return "1 person of your team".to_string();
    }
    format!("{count} people of your team")
}

fn format_brands(count: i64) -> String {
    if count > 1 {
        return format!("your {count} brands");
    }
    "your brand".to_string()
}

pub fn format_end(leaving: &Leaving) -> String {
    if leaving.brands == 0 {
        return format!(
            "The posts that you made stay with the team. After {}, you cannot bring your account back",
            leaving.last_day
        );
    }
    let brands = format_brands(leaving.brands);
    let posts = match leaving.posts {
        0 => "your posts".to_string(),
        count => format!("your {}", format_noun_count(count, "post")),
    };
    let day = &leaving.last_day;
    format!("After {day}, nobody can open {brands}, {posts} and your results again")
}

pub fn format_slow_note(leaving: &Leaving) -> &'static str {
    match leaving.plan {
        Some(plan) if !plan.is_ending => "We stop your plan. Stay on this page",
        _ => "This takes a moment. Stay on this page",
    }
}

pub fn format_left_days(plan: LeavingPlan) -> Option<String> {
    if plan.days_left == 0 {
        return None;
    }
    let days = format_noun_count(plan.days_left, "more day");
    let end = if plan.is_ending {
        "You can use them first, and delete your account later"
    } else {
        "You can stop only the plan, and use them first"
    };
    Some(format!("Your plan has {days}. {end}"))
}

pub fn format_left_work(left: &LeftAccount) -> String {
    let work = match left.posts {
        0 => "Your settings and the ads you saved".to_string(),
        count => format!("{} and the results", format_noun_count(count, "post")),
    };
    if left.brands > 1 {
        let others = format_noun_count(left.brands - 1, "more brand");
        return format!("{others}. {work}");
    }
    work
}

pub fn format_plan_after(paid_until: Option<&str>) -> String {
    match paid_until {
        Some(day) => format!(
            "You paid until {day}, so you can write until then. Your plan does not start again by itself"
        ),
        None => {
            "Your plan does not start again by itself. You choose one when you want to write"
                .to_string()
        }
    }
}

pub fn build_leave_problem(error: ApiError) -> Problem {
    match error {
        ApiError::Status(SERVER_SILENT, _) => Problem::build(
            "We deleted nothing",
            "Your plan did not stop, so your account is still here. Try again in a minute",
        ),
        error => error.into(),
    }
}

#[cfg(test)]
#[path = "leave_words_tests.rs"]
mod tests;
