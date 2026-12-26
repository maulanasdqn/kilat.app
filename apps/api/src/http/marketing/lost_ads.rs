use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use kilat_core::domain::added_ad::AddedMark;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::PictureSize;

use crate::http::AppState;

const TURN: Duration = Duration::from_mins(10);
const AFTER_UNDO: Duration = Duration::from_secs(65);

async fn delete_picture(state: &AppState, key: &str) -> Result<(), DomainError> {
    let media = &state.marketing.media;
    for size in PictureSize::ALL {
        media.delete_object(&size.build_key(key)).await?;
    }
    media.delete_object(key).await
}

pub async fn delete_free_picture(state: &AppState, key: &str) -> Result<(), DomainError> {
    let marks = state.marketing.boards.added.list_marks().await?;
    let mut keys = marks.iter().filter_map(|mark| mark.image_key.as_deref());
    if keys.any(|used| used == key) {
        return Ok(());
    }
    delete_picture(state, key).await
}

async fn delete_lost_ad(
    state: &AppState,
    (mark, kept): (&AddedMark, &[&AddedMark]),
) -> Result<(), DomainError> {
    let is_shared = kept.iter().any(|other| other.image_key == mark.image_key);
    if let Some(key) = mark.image_key.as_deref().filter(|_| !is_shared) {
        delete_picture(state, key).await?;
    }
    state.marketing.boards.added.delete_added(mark.id).await
}

pub async fn delete_lost_ads(state: &AppState, now: DateTime<Utc>) -> Result<(), DomainError> {
    let marks = state.marketing.boards.added.list_marks().await?;
    let (lost, kept): (Vec<_>, Vec<_>) = marks.iter().partition(|mark| mark.is_lost(now));
    for mark in lost {
        if let Err(error) = delete_lost_ad(state, (mark, &kept)).await {
            tracing::error!(id = %mark.id, %error, "An added ad was not deleted.");
        }
    }
    Ok(())
}

pub fn start_lost_delete(state: &Arc<AppState>) {
    let state = state.clone();
    tokio::spawn(async move {
        tokio::time::sleep(AFTER_UNDO).await;
        if let Err(error) = delete_lost_ads(&state, Utc::now()).await {
            tracing::error!(%error, "The delete of added ads did not start.");
        }
    });
}

pub async fn run_lost_ads(state: &AppState) {
    let mut timer = tokio::time::interval(TURN);
    timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        timer.tick().await;
        if let Err(error) = delete_lost_ads(state, Utc::now()).await {
            tracing::error!(%error, "The delete of added ads did not start.");
        }
    }
}
