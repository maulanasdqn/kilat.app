use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::header::{HeaderValue, CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use kilat_core::domain::carousel::{Card, Carousel, MAX_LARGE, MAX_SMALL};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::is_public_key;
use kilat_core::domain::post::Post;
use kilat_video::card_look::{CardFace, CardPart};
use kilat_video::card_picture::{build_card_picture, CardSize};
use kilat_video::paint::Paint;
use serde::Deserialize;
use tokio::sync::Semaphore;
use uuid::Uuid;

use super::carousels::find_carousel_post;
use super::post_pictures::load_photo;
use crate::http::access::WorkspaceMember;
use crate::http::error::ApiResult;
use crate::http::AppState;

const CARD_GONE: &str = "This carousel does not have this picture.";
const CARD_EMPTY: &str = "kilat could not make this picture.";
const FRESH_CACHE: &str = "private, no-cache";
const LONG_CACHE: &str = "private, max-age=86400";
const MOST_RENDERS: usize = 2;
static RENDERS: Semaphore = Semaphore::const_new(MOST_RENDERS);

#[derive(Debug, Default, Deserialize, utoipa::IntoParams)]
pub struct CardQuery {
    #[serde(default)]
    pub is_download: bool,
    #[serde(default)]
    pub is_small: bool,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct PreviewQuery {
    pub place: usize,
    #[serde(default)]
    pub large: String,
    #[serde(default)]
    pub small: String,
    pub color: String,
    pub image_key: Option<String>,
}

fn find_part(place: usize, count: usize) -> CardPart {
    if place == 0 {
        CardPart::First
    } else if place + 1 >= count {
        CardPart::Last
    } else {
        CardPart::Middle
    }
}

async fn render_card(
    state: &AppState,
    (post, carousel): (&Post, &Carousel),
    (card, place, size): (Card, usize, CardSize),
) -> Result<Vec<u8>, DomainError> {
    let photo = match &card.image_key {
        Some(key) => load_photo(state, (post, key)).await?,
        None => None,
    };
    let brand = carousel.brand.clone();
    let colors = carousel.colors.iter();
    let accents: Vec<Paint> = colors.filter_map(|row| Paint::parse(&row.color)).collect();
    let part = find_part(place, carousel.cards.len());
    let internal = |error: anyhow::Error| DomainError::Internal(error);
    let turn = RENDERS.acquire().await;
    let _turn = turn.map_err(|error| internal(error.into()))?;
    let work = tokio::task::spawn_blocking(move || {
        let face = CardFace {
            large: &card.large,
            small: &card.small,
            brand: &brand,
            part,
            back: Paint::parse(&card.color).unwrap_or(Paint::DARK),
            accents: &accents,
            has_photo: photo.is_some(),
        };
        let photo = photo.as_ref().map(|photo| photo.bytes.as_slice());
        let picture = build_card_picture(&face, photo, size);
        picture.or_else(|| {
            let face = CardFace {
                has_photo: false,
                ..face
            };
            build_card_picture(&face, None, size)
        })
    });
    let picture = work.await.map_err(|error| internal(error.into()))?;
    picture.ok_or_else(|| internal(anyhow::anyhow!(CARD_EMPTY)))
}

fn build_answer(bytes: Vec<u8>, cache: &'static str) -> Response {
    let mut answer = bytes.into_response();
    let fields = answer.headers_mut();
    fields.insert(CONTENT_TYPE, HeaderValue::from_static("image/jpeg"));
    fields.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    answer
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/carousel/{place}", tag = "Posts",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"),
           ("place" = usize, Path, description = "The place of the picture, from 0"), CardQuery),
    responses((status = 200, description = "A picture of 1080 x 1350"),
              (status = 404, description = "Not found")))]
pub async fn read_card_file(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path((id, place)): Path<(Uuid, usize)>,
    Query(query): Query<CardQuery>,
) -> ApiResult<Response> {
    let (post, carousel) = find_carousel_post(&state, &member, id).await?;
    let card = carousel.cards.get(place).cloned();
    let card = card.ok_or_else(|| DomainError::NotFound(CARD_GONE.to_string()))?;
    let size = if query.is_small {
        CardSize::Small
    } else {
        CardSize::Full
    };
    let bytes = render_card(&state, (&post, &carousel), (card, place, size)).await?;
    let has_version = query.version.is_some();
    let cache = if has_version { LONG_CACHE } else { FRESH_CACHE };
    let mut answer = build_answer(bytes, cache);
    if query.is_download {
        let line = format!("attachment; filename=\"kilat-{}.jpg\"", place + 1);
        let line = HeaderValue::from_str(&line).map_err(|err| DomainError::Internal(err.into()))?;
        answer.headers_mut().insert(CONTENT_DISPOSITION, line);
    }
    Ok(answer)
}

#[utoipa::path(get, path = "/api/v1/posts/{id}/carousel/preview", tag = "Posts",
    security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID"), PreviewQuery),
    responses((status = 200, description = "A small picture with words that are not saved"),
              (status = 404, description = "Not found")))]
pub async fn read_card_preview(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(query): Query<PreviewQuery>,
) -> ApiResult<Response> {
    let (post, carousel) = find_carousel_post(&state, &member, id).await?;
    let card = Card {
        large: query.large.chars().take(MAX_LARGE).collect(),
        small: query.small.chars().take(MAX_SMALL).collect(),
        color: query.color,
        image_key: query.image_key.filter(|key| is_public_key(key)),
    };
    let work = (card, query.place, CardSize::Small);
    let bytes = render_card(&state, (&post, &carousel), work).await?;
    Ok(build_answer(bytes, LONG_CACHE))
}
