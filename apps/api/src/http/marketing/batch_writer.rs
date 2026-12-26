use std::sync::Arc;

use chrono::Utc;
use kilat_core::application::batch_mail::BatchLetter;
use kilat_core::application::empty_week_mail::BRANDS_PAGE;
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::{build_picture_link, PictureSize};
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_batch::{BatchIdea, BatchRow, PostBatch};
use kilat_core::domain::post_failure::WRITE_FAILED;
use uuid::Uuid;

use super::credits::save_work_end;
use super::post_checks::find_own_post;
use super::post_create::{start_post, write_started, PostRequest};
use super::post_letters::take_mail_turns;
use super::post_setup::take_post_slot;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const BATCH_PAGE: &str = "/publish/week";

fn build_request(idea: &BatchIdea) -> PostRequest {
    PostRequest {
        ad_id: idea.ad_id,
        idea: idea.idea.clone(),
        theme: idea.theme.clone(),
        like_id: idea.like_id,
        opening: idea.opening,
        product_id: idea.product_id,
        image_key: idea.image_key.clone(),
        question_id: idea.question_id,
        angle: idea.angle,
        ..PostRequest::default()
    }
}

async fn start_old_post(
    state: &AppState,
    member: &WorkspaceMember,
    id: Uuid,
) -> ApiResult<(Post, Option<Uuid>)> {
    let post = find_own_post(state, member, id).await?;
    let use_id = take_post_slot(state, member, false).await?;
    let service = state.marketing.posts.find_service()?;
    Ok((service.start_write(post, 0).await?, use_id))
}

fn find_problem(error: DomainError) -> String {
    match error {
        DomainError::QuotaExceeded(text)
        | DomainError::InvalidInput(text)
        | DomainError::NotFound(text) => text,
        error => {
            tracing::error!(%error, "A post of a week did not start.");
            WRITE_FAILED.to_string()
        }
    }
}

async fn write_row(
    state: &AppState,
    member: &WorkspaceMember,
    (place, row): (usize, &BatchRow),
) -> Result<(), DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let started = match row.post_id {
        Some(id) => start_old_post(state, member, id).await,
        None => start_post(state, member, &build_request(&row.idea)).await,
    };
    let (post, use_id) = match started {
        Ok(started) => started,
        Err(error) => {
            let problem = Some(find_problem(error.0));
            let row = BatchRow {
                problem,
                ..row.clone()
            };
            return posts
                .save_batch_row(member.workspace_id, (place, &row))
                .await;
        }
    };
    let row = BatchRow {
        post_id: Some(post.id),
        problem: None,
        ..row.clone()
    };
    posts
        .save_batch_row(member.workspace_id, (place, &row))
        .await?;
    let is_done = write_started(state, member.build_reader()?, (post, None)).await;
    save_work_end(state, (use_id, is_done)).await;
    Ok(())
}

async fn list_ready_posts(state: &AppState, batch: &PostBatch) -> Result<Vec<Post>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let mut ready = Vec::new();
    for id in batch.rows.iter().filter_map(|row| row.post_id) {
        let found = posts.find_post(batch.workspace_id, id).await?;
        ready.extend(found.filter(|post| post.state == PostState::Ready));
    }
    Ok(ready)
}

async fn find_batch_person(
    state: &AppState,
    batch: &PostBatch,
) -> Result<Option<Person>, DomainError> {
    let accounts = &state.accounts;
    let Some(person_id) = batch.person_id.filter(|_| accounts.has_mail) else {
        return Ok(None);
    };
    let person = accounts.mails.find_mail_person(person_id).await?;
    let own = accounts.brands.list_own_brands(person_id).await?;
    Ok(person.filter(|person| Person::is_confirmed(person) && own.contains(&batch.workspace_id)))
}

async fn send_batch_mail(state: &AppState, workspace_id: Uuid) -> Result<(), DomainError> {
    let ended_at = Utc::now();
    tokio::time::sleep(state.marketing.posts.batch_wait).await;
    let posts = &state.marketing.posts.find_service()?.posts;
    let batch = posts.find_batch(workspace_id).await?;
    let Some(batch) = batch.filter(|batch| !batch.is_seen(ended_at)) else {
        return Ok(());
    };
    let Some(person) = find_batch_person(state, &batch).await? else {
        return Ok(());
    };
    if batch.weekly.is_some() {
        take_mail_turns(state, (vec![person.clone()], ended_at)).await?;
    }
    let ready = list_ready_posts(state, &batch).await?;
    let first = ready.first();
    let image_key = first.and_then(|post| post.product.image_key.as_deref());
    let accounts = &state.accounts;
    let site_url = accounts.service.build_page_link("");
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let build_link = |page: &str| {
        let path = format!("/open/{workspace_id}?to={page}");
        accounts.service.build_page_link(&path)
    };
    let letter = BatchLetter {
        to: person.email,
        brand: brand.details.name,
        link: build_link(BATCH_PAGE),
        follow_link: build_link(BRANDS_PAGE),
        first_line: first.map(Post::format_short_title),
        picture: build_picture_link(&site_url, image_key, PictureSize::Small),
        ready: ready.len(),
        count: batch.rows.len(),
        weekly: batch.weekly,
    };
    accounts.service.send_mail(&letter.build_mail()).await
}

async fn write_batch(state: &AppState, member: &WorkspaceMember, rows: Vec<(usize, BatchRow)>) {
    for (place, row) in &rows {
        if let Err(error) = Box::pin(write_row(state, member, (*place, row))).await {
            tracing::error!(%error, "A post of a week was not written.");
        }
    }
    let Ok(service) = state.marketing.posts.find_service() else {
        return;
    };
    if let Err(error) = service.posts.close_batch(member.workspace_id).await {
        tracing::error!(%error, "The posts of a week did not close.");
    }
    if let Err(error) = send_batch_mail(state, member.workspace_id).await {
        tracing::error!(%error, "An email about a week was not sent.");
    }
}

pub fn start_batch_work(
    state: &Arc<AppState>,
    member: WorkspaceMember,
    rows: Vec<(usize, BatchRow)>,
) {
    let state = state.clone();
    tokio::spawn(async move { Box::pin(write_batch(&state, &member, rows)).await });
}
