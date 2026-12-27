use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::Post;
use kilat_core::domain::post_batch::{BatchRow, PostBatch, RowState};
use kilat_core::domain::post_plan::{build_local_time, find_plan_moment, LocalTime, PlanTime};
use kilat_core::domain::post_review::list_open_posts;
use serde::Serialize;
use uuid::Uuid;

use super::batch_writer::batch_wait::{has_few_credits, load_batch_wait, BatchWait};
use super::post_setup::load_allowance;
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct BatchRowView {
    pub place: usize,
    pub state: RowState,
    pub title: String,
    pub post_id: Option<Uuid>,
    pub image_key: Option<String>,
    pub image_url: Option<String>,
    pub problem: Option<String>,
    pub time: Option<LocalTime>,
    pub is_planned: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct BatchView {
    pub is_running: bool,
    pub ready: usize,
    pub can_mail: bool,
    pub rows: Vec<BatchRowView>,
    pub wait: Option<BatchWait>,
}

struct DayFinder {
    zone: Tz,
    now: DateTime<Utc>,
    used: Vec<DateTime<Utc>>,
    is_short: bool,
}

impl DayFinder {
    fn find_next(&mut self) -> Option<LocalTime> {
        let clock = (self.zone, self.now);
        let next = find_plan_moment(&PlanTime::Next, clock, &self.used).ok()?;
        self.used.push(next);
        Some(build_local_time(next, clock))
    }
}

fn build_row(
    (place, row): (usize, &BatchRow),
    (batch, post): (&PostBatch, Option<Post>),
    days: &mut DayFinder,
) -> BatchRowView {
    let state = post.as_ref().map(RowState::build_post);
    let state = state.unwrap_or_else(|| batch.find_state(row, days.now));
    let state = match state {
        RowState::Failed if row.needs_credits || days.is_short => RowState::Waiting,
        state => state,
    };
    let plan = post.as_ref().and_then(|post| post.plan.as_ref());
    let plan = plan.map(|plan| plan.build_local(days.now));
    let is_planned = plan.is_some();
    let time = match (plan, state) {
        (None, RowState::Failed | RowState::Waiting) => None,
        (plan, _) => plan.or_else(|| days.find_next()),
    };
    let product = post.as_ref().map(|post| &post.product);
    let product = product.or(row.product.as_ref());
    let line = post.as_ref().map(|post| post.words.first_line.clone());
    let line = line.filter(|line| !line.is_empty());
    BatchRowView {
        place,
        state,
        title: line.unwrap_or_else(|| row.idea.title.clone()),
        post_id: post.as_ref().map(|post| post.id),
        image_key: product.and_then(|product| product.image_key.clone()),
        image_url: product.and_then(|product| product.image_url.clone()),
        problem: post
            .map_or_else(|| row.problem.clone(), |post| post.problem)
            .filter(|_| state == RowState::Failed),
        time,
        is_planned,
    }
}

fn build_rows(batch: &PostBatch, all: &[Post], mut days: DayFinder) -> Vec<BatchRowView> {
    let others = list_open_posts(all.to_vec(), days.now).into_iter();
    for _ in others.filter(|post| !batch.has_post(post.id)) {
        days.find_next();
    }
    let mut rows = Vec::new();
    for (place, row) in batch.rows.iter().enumerate() {
        let found = all.iter().find(|post| Some(post.id) == row.post_id);
        if row.post_id.is_some() && found.is_none() {
            continue;
        }
        rows.push(build_row((place, row), (batch, found.cloned()), &mut days));
    }
    rows
}

pub async fn build_batch_view(
    state: &AppState,
    member: &WorkspaceMember,
    (batch, zone): (PostBatch, Tz),
) -> Result<BatchView, DomainError> {
    let (posts, owner) = (
        &state.marketing.posts.find_service()?.posts,
        member.workspace_id,
    );
    let (all, planned) = tokio::try_join!(posts.list_posts(owner), posts.list_planned(owner))?;
    let now = Utc::now();
    let plans = planned.iter().filter_map(|post| post.plan.as_ref());
    let is_short = has_few_credits(&load_allowance(state, member).await?);
    let days = DayFinder {
        is_short,
        zone,
        now,
        used: plans.map(|plan| plan.goes_out_at).collect(),
    };
    let all = all.into_iter().map(|post| post.build_current(now));
    let rows = build_rows(&batch, &all.collect::<Vec<Post>>(), days);
    let count_rows = |state| rows.iter().filter(|row| row.state == state).count();
    let waiting = rows.iter().filter(|row| row.state == RowState::Waiting);
    let waiting = waiting.map(|row| batch.rows[row.place].idea.has_cards);
    let wait = load_batch_wait(state, member, &waiting.collect::<Vec<bool>>()).await?;
    Ok(BatchView {
        is_running: batch.is_running(now),
        ready: count_rows(RowState::Ready),
        wait,
        can_mail: state.accounts.has_mail && member.is_confirmed,
        rows,
    })
}
