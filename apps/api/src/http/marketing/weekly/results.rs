use chrono::{DateTime, Utc};
use kilat_core::application::result_mail::NextWork;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::week_result::{find_week_result, WeekResult};
use uuid::Uuid;

use super::ideas::{find_idea_product, load_sources};
use crate::http::access::WorkspaceMember;
use crate::http::marketing::results::load_results;
use crate::http::AppState;

pub async fn load_week_result(
    state: &AppState,
    workspace_id: Uuid,
    week: (DateTime<Utc>, &[String]),
) -> Result<Option<WeekResult>, DomainError> {
    if state.marketing.posts.service.is_none() {
        return Ok(None);
    }
    let results = load_results(state, workspace_id).await?;
    Ok(find_week_result(&results, week))
}

pub async fn find_next_work(
    state: &AppState,
    member: &WorkspaceMember,
    now: DateTime<Utc>,
) -> Result<Option<NextWork>, DomainError> {
    let sources = load_sources(state, member).await;
    let (sources, _) = sources.map_err(|error| error.0)?;
    let ideas = sources.list_ready_ideas(now);
    Ok(ideas.first().map(|idea| {
        let product = find_idea_product(&sources, idea);
        NextWork {
            title: idea.build_batch_idea(product.as_ref()).title,
            path: idea.build_page_path(),
        }
    }))
}
