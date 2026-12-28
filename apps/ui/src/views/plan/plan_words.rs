use crate::api::credit_types::BillingStatus;
use crate::api::credit_types::Invoice;
use crate::api::credit_types::PaidPlan;
use crate::api::credit_types::PlanKind;
use crate::api::credit_types::PlanView;
use crate::api::credit_types::WorkCredits;
use crate::api::credit_types::WorkKind;
use crate::views::dates::format_date;
use crate::views::format::format_count;
use crate::views::format::format_noun_count;
use crate::views::format::format_price;

const PERCENT: i64 = 100;

pub fn format_plan_name(plan: PlanKind) -> &'static str {
    match plan {
        PlanKind::Trial => "Free trial",
        PlanKind::Starter => "Starter",
        PlanKind::Pro => "Pro",
    }
}

pub fn format_plan_start(plan: PlanKind, credits: Option<i64>) -> String {
    let start = format!("{} is your plan now", format_plan_name(plan));
    match credits {
        Some(credits) => format!("{start}, with {} new credits", format_count(credits)),
        None => start,
    }
}

pub fn format_bill(cents: i64, currency: &str) -> String {
    let price = format_price(Some(cents), &currency.to_uppercase());
    price.strip_suffix(".00").unwrap_or(&price).to_string()
}

pub fn find_shown_plan(current: PlanKind, paid: &PaidPlan) -> PlanKind {
    if current == PlanKind::Trial {
        paid.plan
    } else {
        current
    }
}

pub fn is_next_smaller(plan: &PlanView) -> bool {
    let paid = plan.subscription.as_ref();
    let has_other = paid.is_some_and(|paid| paid.plan != plan.plan && !paid.is_ending);
    has_other && plan.plan != PlanKind::Trial
}

pub fn format_plan_title(plan: &PlanView) -> String {
    let Some(paid) = &plan.subscription else {
        return format_plan_name(plan.plan).to_string();
    };
    let shown = find_shown_plan(plan.plan, paid);
    let name = format_plan_name(shown);
    if shown == paid.plan {
        let price = format_bill(paid.next_bill_cents, &paid.currency);
        return format!("{name}, {price} a month");
    }
    name.to_string()
}

pub fn format_plan_end(plan: &PlanView) -> String {
    let day = |moment: &str| format_date(moment).unwrap_or_default();
    let Some(paid) = &plan.subscription else {
        let verb = if plan.is_over { "ended" } else { "ends" };
        return format!("It {verb} on {}", day(&plan.ends_at));
    };
    let next = day(&paid.next_bill_at);
    if plan.is_over && plan.plan != PlanKind::Trial {
        return "Your plan waits for your payment".to_string();
    }
    if paid.is_ending {
        return format!("It ends on {next}. You pay nothing more");
    }
    if paid.status == BillingStatus::PastDue {
        return "The last bill is still open".to_string();
    }
    let bill = format_bill(paid.next_bill_cents, &paid.currency);
    if plan.plan == PlanKind::Trial {
        return format!("Your trial is free until {next}. Then you pay {bill}");
    }
    if plan.plan == paid.plan {
        return format!("Next bill on {next}");
    }
    let name = format_plan_name(paid.plan);
    format!("{name} starts on {next}, for {bill} a month")
}

pub fn format_new_credits(plan: &PlanView) -> Option<String> {
    let paid = plan.subscription.as_ref().filter(|paid| !paid.is_ending)?;
    let count = format_count(paid.next_credits);
    if paid.status == BillingStatus::PastDue {
        return Some(format!("{count} new credits come after the payment"));
    }
    let day = format_date(&paid.next_bill_at)?;
    Some(format!("{count} new credits come on {day}"))
}

pub fn format_invoice_line(invoice: &Invoice) -> String {
    let day = format_date(&invoice.created_at).unwrap_or_default();
    let price = format_bill(invoice.cents, &invoice.currency);
    let end = if invoice.is_paid {
        ""
    } else {
        ", not paid yet"
    };
    format!("{day}, {price}{end}")
}

pub fn format_missing_credits(price: i64, left: i64) -> String {
    let (price, left) = (format_count(price), format_count(left));
    format!("This post needs {price} credits. You have {left}")
}

pub fn format_credit_title(plan: &PlanView) -> String {
    if !plan.is_over {
        return format_credits_left(plan.credits_left, plan.posts_left);
    }
    let name = match plan.plan {
        PlanKind::Trial => "trial",
        PlanKind::Starter | PlanKind::Pro => "plan",
    };
    format!("Your {name} ended")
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
        WorkKind::Carousel => "carousel",
        WorkKind::Article => "article",
        WorkKind::Email => "email",
        WorkKind::Look => "own question",
    };
    [
        format_noun_count(row.count, noun),
        format_noun_count(row.credits, "credit"),
    ]
}

pub fn format_used_before(plan: &PlanView) -> Option<String> {
    let credits = format_noun_count(plan.used_before, "credit");
    (plan.used_before > 0).then(|| format!("You used {credits} before the move"))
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
