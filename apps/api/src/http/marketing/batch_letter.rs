use chrono::Utc;
use kilat_core::application::batch_mail::{BatchLetter, CreditNews};
use kilat_core::application::empty_week_mail::{BILL_PAGE, BRANDS_PAGE};
use kilat_core::domain::account::Person;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::{build_picture_link, PictureSize};
use kilat_core::domain::post::{Post, PostState};
use kilat_core::domain::post_batch::PostBatch;
use kilat_core::domain::post_plan::parse_zone;

use super::batch_wait::{load_batch_wait, BatchWait};
use crate::http::access::WorkspaceMember;
use crate::http::marketing::brand_follows::has_follow_room;
use crate::http::marketing::post_letters::take_mail_turns;
use crate::http::AppState;

const BATCH_PAGE: &str = "/publish/week";
const CREDIT_PAGE: &str = "/settings/credits/empty?post=writing";

pub async fn list_ready_posts(
    state: &AppState,
    batch: &PostBatch,
) -> Result<Vec<Post>, DomainError> {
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

fn find_credit_page(wait: &BatchWait) -> &'static str {
    if wait.has_open_bill {
        BILL_PAGE
    } else {
        CREDIT_PAGE
    }
}

async fn build_letter(
    state: &AppState,
    member: &WorkspaceMember,
    (batch, person): (PostBatch, Person),
) -> Result<BatchLetter, DomainError> {
    let workspace_id = member.workspace_id;
    let ready = list_ready_posts(state, &batch).await?;
    let first = ready.first();
    let image_key = first.and_then(|post| post.product.image_key.as_deref());
    let service = &state.accounts.service;
    let build_link =
        |page: &str| service.build_page_link(&format!("/open/{workspace_id}?to={page}"));
    let wait = load_batch_wait(state, member, &batch.list_waiting()).await?;
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let zone = brand.time_zone.as_deref().map(parse_zone).transpose()?;
    let zone = zone.unwrap_or_default();
    let credits = wait.map(|wait| CreditNews {
        link: wait.can_add.then(|| build_link(find_credit_page(&wait))),
        has_open_bill: wait.has_open_bill,
        count: wait.count,
        opens_at: wait.opens_at.map(|day| day.with_timezone(&zone)),
        owner: wait.owner,
    });
    let can_follow = has_follow_room(state, member).await?;
    let site_url = service.build_page_link("");
    Ok(BatchLetter {
        to: person.email,
        brand: brand.details.name,
        link: build_link(BATCH_PAGE),
        follow_link: can_follow.then(|| build_link(BRANDS_PAGE)),
        first_line: first.map(Post::format_short_title),
        picture: build_picture_link(&site_url, image_key, PictureSize::Small),
        ready: ready.len(),
        count: batch.rows.len(),
        weekly: batch.weekly,
        credits,
    })
}

pub async fn send_batch_mail(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<(), DomainError> {
    let (ended_at, workspace_id) = (Utc::now(), member.workspace_id);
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
    let letter = build_letter(state, member, (batch, person)).await?;
    let mail = letter.build_mail();
    state.accounts.service.send_mail(&mail).await
}
