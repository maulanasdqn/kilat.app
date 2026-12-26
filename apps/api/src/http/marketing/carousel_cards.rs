use crate::http::valid_json::ValidJson;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::Json;
use kilat_core::domain::carousel::Card;
use kilat_core::domain::carousel_check::{build_card_facts, find_card_claim, has_price};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::left_out::join_card_texts;
use kilat_core::domain::post::{Post, PostClaim};
use kilat_core::domain::post_port::PostFacts;
use kilat_video::card_picture::can_show_text;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::carousels::{find_open_carousel, save_carousel};
use super::post_claims::{read_proof, ClaimRequest};
use super::post_pictures::validate_picture;
use super::post_source::load_facts;
use super::posts::left_words::build_with_own;
use super::posts::{build_view, PostView};
use crate::add_body_rules;
use crate::http::access::WorkspaceMember;
use crate::http::body_rules::LIST_LIMIT;
use crate::http::domain_rules::post_rules::build_card_rules;
use crate::http::error::ApiResult;
use crate::http::marketing::post_claims::build_claim_rules;
use crate::http::AppState;
use zod_rs::prelude::*;

const WRONG_LETTERS: &str =
    "A picture cannot show some of these letters. Use words with no emojis.";
const PRICE_WORDS: &str = "A price can change. Write it in the words under the pictures.";

#[derive(Deserialize, utoipa::ToSchema)]
pub struct CardsRequest {
    pub cards: Vec<Card>,
    pub proof: Option<ClaimRequest>,
}

add_body_rules! {
    CardsRequest => object().field("cards", array(build_card_rules()).max(LIST_LIMIT)).optional_field("proof", build_claim_rules());
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct CardsAnswer {
    pub post: PostView,
    pub claim: Option<PostClaim>,
}

async fn validate_cards(
    state: &AppState,
    member: &WorkspaceMember,
    (post, old, cards): (&Post, &[Card], &[Card]),
) -> ApiResult<()> {
    let texts = cards.iter().flat_map(Card::list_texts);
    if !texts.into_iter().all(can_show_text) {
        return Err(DomainError::InvalidInput(WRONG_LETTERS.to_string()).into());
    }
    let is_old = |key: &String| old.iter().any(|card| card.image_key.as_ref() == Some(key));
    let keys = cards.iter().filter_map(|card| card.image_key.as_ref());
    for key in keys.filter(|key| !is_old(key)) {
        validate_picture(state, (member.workspace_id, post), key).await?;
    }
    Ok(())
}

fn validate_prices((cards, old): (&[Card], &[Card]), facts: &PostFacts) -> Result<(), DomainError> {
    let old_texts: Vec<&str> = old.iter().flat_map(Card::list_texts).collect();
    let mut texts = cards.iter().flat_map(Card::list_texts);
    if texts.any(|text| !old_texts.contains(&text) && has_price(text, facts)) {
        return Err(DomainError::InvalidInput(PRICE_WORDS.to_string()));
    }
    Ok(())
}

fn find_new_claim(
    post: &mut Post,
    cards: (&[Card], &[Card]),
    (facts, proof): (&PostFacts, Option<&ClaimRequest>),
) -> Result<Option<PostClaim>, DomainError> {
    let Some(claim) = find_card_claim(cards, post, facts) else {
        return Ok(None);
    };
    let proof = proof.filter(|proof| proof.sentence == claim.sentence);
    let Some(proof) = proof else {
        return Ok(Some(claim));
    };
    post.proofs.extend(read_proof(proof, &claim)?);
    Ok(find_card_claim(cards, post, facts))
}

#[utoipa::path(put, path = "/api/v1/posts/{id}/carousel", tag = "Posts", security(("api_key" = [])),
    params(("id" = Uuid, Path, description = "Post ID")), request_body = CardsRequest,
    responses((status = 200, body = CardsAnswer, description = "The new pictures. With a claim, kilat saved nothing and asks if a sentence is true"),
              (status = 400, description = "The words are too long, or a letter has no picture"),
              (status = 409, description = "The post went out")))]
pub async fn save_cards(
    member: WorkspaceMember,
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    ValidJson(body): ValidJson<CardsRequest>,
) -> ApiResult<Json<CardsAnswer>> {
    let (mut post, old) = find_open_carousel(&state, &member, id).await?;
    let carousel = old.build_changed(&body.cards)?;
    let cards = (&post, old.cards.as_slice(), carousel.cards.as_slice());
    validate_cards(&state, &member, cards).await?;
    let facts = load_facts(&state, member.build_reader()?, &post).await?;
    let facts = build_card_facts(&facts, &post);
    validate_prices((&carousel.cards, &old.cards), &facts)?;
    let proof = body.proof.as_ref();
    let claim = find_new_claim(&mut post, (&carousel.cards, &old.cards), (&facts, proof))?;
    if claim.is_none() {
        let old = post.words.build_text() + "\n" + &join_card_texts(&old.cards);
        let new = join_card_texts(&carousel.cards);
        let texts = (post, (old.as_str(), new.as_str()));
        post = build_with_own(&state, member.workspace_id, texts).await?;
        post = save_carousel(&state, (post, carousel)).await?;
    }
    let post = build_view(&state, post);
    Ok(Json(CardsAnswer { post, claim }))
}
