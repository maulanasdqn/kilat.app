use std::sync::Arc;

use chrono::Utc;
use kilat_core::domain::carousel::Carousel;
use kilat_core::domain::credit::WorkKind;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::{ChangeRequest, Post, PostState};
use kilat_core::domain::shop::ShopReader;
use uuid::Uuid;

use super::super::carousel_routes::carousel_checks::load_look;
use super::super::carousels::{save_carousel, save_written_cards};
use super::super::credits::save_work_end;
use super::super::post_allowance::Allowance;
use super::super::post_setup::{load_allowance, take_post_slot, take_work_slot};
use super::super::post_source::load_request;
use super::super::product_wait::load_product_read;
use super::super::write_stop::WriteStop;
use crate::http::access::WorkspaceMember;
use crate::http::AppState;

const CHECK_FIRST: &str =
    "kilat did not make the pictures yet, because your site does not say each sentence.";

#[derive(Debug, Clone, Copy, Default)]
pub struct WorkUses {
    pub post: Option<Uuid>,
    pub cards: Option<Uuid>,
}

fn validate_whole_price(allowance: &Allowance) -> Result<(), DomainError> {
    let Some(line) = &allowance.credits else {
        return Ok(());
    };
    let (price, left) = (line.get_price(true), line.left);
    let is_short = left < price && matches!(line.stop, None | Some(WriteStop::Credits));
    let error =
        || DomainError::QuotaExceeded(format!("This needs {price} credits. You have {left}."));
    is_short.then(error).map_or(Ok(()), Err)
}

pub async fn take_work_uses(
    state: &AppState,
    member: &WorkspaceMember,
    (is_article, has_cards): (bool, bool),
) -> Result<WorkUses, DomainError> {
    if has_cards {
        validate_whole_price(&load_allowance(state, member).await?)?;
    }
    let mut uses = WorkUses {
        post: take_post_slot(state, member, is_article).await?,
        cards: None,
    };
    if has_cards {
        match take_work_slot(state, member, WorkKind::Carousel).await {
            Ok(cards) => uses.cards = cards,
            Err(error) => {
                save_work_end(state, (uses.post, false)).await;
                return Err(error);
            }
        }
    }
    Ok(uses)
}

async fn create_wanted_cards(
    state: &AppState,
    (workspace_id, post): (Uuid, Post),
) -> Result<Post, DomainError> {
    let (brand, colors) = load_look(state, workspace_id).await?;
    let carousel = Carousel {
        is_wanted: true,
        ..Carousel::start(None, (&brand, colors), Utc::now())
    };
    save_carousel(state, (post, carousel)).await
}

async fn save_question(state: &AppState, post: &Post) {
    let posts = state
        .marketing
        .posts
        .find_service()
        .map(|found| &found.posts);
    let saved = match posts {
        Ok(posts) => posts.save_post(post).await,
        Err(error) => Err(error),
    };
    if let Err(error) = saved {
        tracing::error!(id = %post.id, %error, "The question about the stock was not saved.");
    }
}

async fn write_started(
    state: &AppState,
    reader: ShopReader,
    (post, change): (Post, Option<ChangeRequest>),
) -> bool {
    let Some(service) = &state.marketing.posts.service else {
        return false;
    };
    let post = match load_product_read(state, reader, post.clone()).await {
        Ok(post) if post.state == PostState::Failed => {
            save_question(state, &post).await;
            return false;
        }
        Ok(post) => post,
        Err(error) => {
            service.save_failed(post, &error).await;
            return false;
        }
    };
    match load_request(state, reader, &post).await {
        Ok((mut request, ad)) => {
            request.change = change.map(|change| (change, post.words.clone()));
            service.write_post(post, (&request, ad.as_ref())).await
        }
        Err(error) => {
            service.save_failed(post, &error).await;
            false
        }
    }
}

async fn write_wanted_cards(
    state: &AppState,
    reader: ShopReader,
    id: Uuid,
) -> Result<bool, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let found = posts.find_post(reader.workspace_id, id).await?;
    let carousel = found.as_ref().and_then(|post| post.carousel.clone());
    let (Some(post), Some(old)) = (found, carousel) else {
        return Ok(false);
    };
    if !post.claims.is_empty() {
        save_carousel(state, (post, old.build_stopped(CHECK_FIRST))).await?;
        return Ok(false);
    }
    let look = (old.brand.as_str(), old.colors.clone());
    let carousel = Carousel::start(Some(&old), look, Utc::now());
    let post = save_carousel(state, (post, carousel)).await?;
    save_written_cards(state, reader, &post).await
}

pub async fn write_whole_post(
    state: &AppState,
    reader: ShopReader,
    (post, change, uses): (Post, Option<ChangeRequest>, WorkUses),
) {
    let (id, has_cards) = (post.id, post.must_get_cards());
    let is_written = write_started(state, reader, (post, change)).await;
    save_work_end(state, (uses.post, is_written)).await;
    if !has_cards {
        return;
    }
    let is_done = is_written
        && write_wanted_cards(state, reader, id)
            .await
            .unwrap_or_else(|error| {
                tracing::error!(%id, %error, "A carousel was not saved.");
                false
            });
    save_work_end(state, (uses.cards, is_done)).await;
}

pub fn start_writing(
    state: &Arc<AppState>,
    reader: ShopReader,
    work: (Post, Option<ChangeRequest>, WorkUses),
) {
    let state = state.clone();
    tokio::spawn(async move { Box::pin(write_whole_post(&state, reader, work)).await });
}

pub async fn save_wanted_cards(
    state: &AppState,
    (workspace_id, post): (Uuid, Post),
    uses: WorkUses,
) -> Result<(Post, WorkUses), DomainError> {
    let id = post.id;
    let created = create_wanted_cards(state, (workspace_id, post)).await;
    if created.is_err() {
        save_work_end(state, (uses.post, false)).await;
        save_work_end(state, (uses.cards, false)).await;
        let posts = &state.marketing.posts.find_service()?.posts;
        posts.delete_post(workspace_id, id).await?;
    }
    created.map(|post| (post, uses))
}
