use kilat_core::domain::credit::{PlanKind, WorkKind};
use serde::Serialize;

use super::credits::PlanView;

const FREE_POSTS: i64 = 2;
pub const CONFIRM_FIRST: &str = "Confirm your email to write more posts.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum WriteStop {
    TrialOver,
    PlanOver,
    Credits,
    Email,
}

pub fn is_credit_empty(plan: &PlanView) -> bool {
    plan.is_over || plan.posts_left == 0
}

pub fn find_write_stop(plan: &PlanView, needs_email: bool) -> Option<WriteStop> {
    let is_trial = plan.plan == PlanKind::Trial;
    if plan.is_over {
        return Some(if is_trial {
            WriteStop::TrialOver
        } else {
            WriteStop::PlanOver
        });
    }
    if plan.posts_left == 0 {
        return Some(WriteStop::Credits);
    }
    let is_email_next = count_free_posts(plan, needs_email) == Some(0);
    is_email_next.then_some(WriteStop::Email)
}

pub fn count_free_posts(plan: &PlanView, needs_email: bool) -> Option<i64> {
    let is_free = plan.plan == PlanKind::Trial && plan.subscription.is_none();
    if !needs_email || !is_free {
        return None;
    }
    let posts = plan.work.iter().find(|row| row.work == WorkKind::Post);
    Some((FREE_POSTS - posts.map_or(0, |row| row.count)).max(0))
}
