use chrono::{Duration, Utc};
use futures_util::future::join_all;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::marketing::{Ad, AdDraft, Technique};
use kilat_core::domain::media::{is_public_key, ImageOwner, ImageTarget};
use kilat_core::domain::post::{Post, PostProduct};
use kilat_core::domain::post_lesson::{PostExample, PostOpening};
use kilat_core::domain::post_port::{AdReasons, PostFacts, WriteRequest};
use kilat_core::domain::shop::ShopReader;
use kilat_core::domain::source_search::format_month;
use kilat_core::domain::week_idea::HIDE_DAYS;
use uuid::Uuid;

use super::boards::added_ads::find_open_ad;
use crate::http::AppState;
use post_facts::build_turn_facts;

#[path = "post_facts.rs"]
mod post_facts;

const READS_PER_POST: i64 = 3;
const AD_UNREAD: &str = "The ad was not read.";
const FEWEST_WORDS: usize = 3;
const MOST_LINES: usize = 20;

pub fn has_ad_words(ad: &AdDraft) -> bool {
    let brand = ad.brand.as_deref().unwrap_or_default();
    let is_name = [format!("{brand} on Google"), format!("{brand} ad")].contains(&ad.title);
    let title = if is_name { "" } else { ad.title.as_str() };
    let body = ad.body.as_deref().unwrap_or_default();
    let words = title.split_whitespace().chain(body.split_whitespace());
    words.count() >= FEWEST_WORDS
}

fn build_reasons(technique: Technique) -> AdReasons {
    let details = technique.details;
    AdReasons {
        start: details.hook,
        offer: details.offer,
        last_sentence: details.call_to_action,
    }
}

pub async fn load_reasons(
    state: &AppState,
    workspace_id: Uuid,
    ad: &Ad,
) -> Result<Option<AdReasons>, DomainError> {
    let marketing = &state.marketing;
    let repository = &marketing.repository;
    let saved = repository.find_ad_technique(ad.tenant_id, ad.id).await?;
    if let Some(saved) = saved {
        return Ok(Some(build_reasons(saved)));
    }
    let Some(analysis) = marketing.analysis.as_ref() else {
        return Ok(None);
    };
    let key = format!("ad_reads:{}", format_month(Utc::now()));
    let limit = marketing.posts.monthly_total * READS_PER_POST;
    let slots = &marketing.brand_state.searches;
    if !has_ad_words(&ad.details) || !slots.try_take_slot(&key, limit).await? {
        return Ok(None);
    }
    let draft = analysis.analyze_ad(workspace_id, ad).await?;
    let saved = repository.create_technique(ad, &draft).await?;
    Ok(Some(build_reasons(saved)))
}

pub async fn load_facts(
    state: &AppState,
    reader: ShopReader,
    post: &Post,
) -> Result<PostFacts, DomainError> {
    let brands = &state.marketing.brands;
    let details = brands.find_brand(reader.workspace_id).await?.details;
    let facts = details.build_safe_facts();
    Ok(PostFacts {
        brand: details.name,
        sells: details.offer,
        product: post.product.title.clone(),
        price: post.product.format_shown_price(),
        product_text: post.product.build_text(),
        facts_of_the_brand: facts.list_lines(),
        way_to_buy: Some(facts.way_to_buy).filter(|way| !way.is_empty()),
        words_of_the_owner: post.build_known_words(),
        is_new: post.product.is_new(Utc::now()),
    })
}

pub async fn load_example(
    state: &AppState,
    workspace_id: Uuid,
    (like_id, opening): (Option<Uuid>, Option<PostOpening>),
) -> Result<Option<PostExample>, DomainError> {
    let Some(id) = like_id else {
        return Ok(opening.map(PostExample::build_opening));
    };
    let posts = &state.marketing.posts.find_service()?.posts;
    let liked = posts.find_post(workspace_id, id).await?;
    let liked = liked.filter(|post| post.article.is_none());
    Ok(liked.and_then(|post| post.words.build_example()))
}

async fn list_taken_lines(
    state: &AppState,
    workspace_id: Uuid,
    post: &Post,
) -> Result<Vec<String>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    let batch = posts.find_batch(workspace_id).await?;
    if !batch.is_some_and(|batch| batch.has_post(post.id)) {
        return Ok(Vec::new());
    }
    let since = Utc::now() - Duration::days(HIDE_DAYS);
    let others = posts.list_posts(workspace_id).await?.into_iter();
    let others = others.filter(|other| other.id != post.id && other.created_at > since);
    let lines = others.map(|other| other.words.first_line);
    let lines = lines.filter(|line| !line.is_empty());
    Ok(lines.take(MOST_LINES).collect())
}

async fn load_ad(
    state: &AppState,
    reader: ShopReader,
    post: &Post,
) -> Result<(Option<Ad>, Option<AdReasons>), DomainError> {
    let ad = match post.ad_id {
        Some(id) => find_open_ad(state, reader, id).await?,
        None => None,
    };
    let reasons = match &ad {
        Some(ad) => load_reasons(state, reader.workspace_id, ad).await?,
        None => None,
    };
    if ad.is_some() && reasons.is_none() && post.idea.is_none() {
        return Err(DomainError::Upstream(AD_UNREAD.to_string()));
    }
    Ok((ad, reasons))
}

pub async fn load_request(
    state: &AppState,
    reader: ShopReader,
    post: &Post,
) -> Result<(WriteRequest, Option<AdDraft>), DomainError> {
    let workspace_id = reader.workspace_id;
    let brand = state.marketing.brands.find_brand(workspace_id).await?;
    let details = brand.details;
    let (ad, reasons) = load_ad(state, reader, post).await?;
    let left_out = post.list_open_parts(&details.left_out);
    let facts = load_facts(state, reader, post).await?;
    let source = (workspace_id, post);
    let request = WriteRequest {
        workspace_id: Some(workspace_id),
        reasons,
        facts: build_turn_facts(state, source, (facts, &left_out)).await?,
        buyers: details.buyers,
        tone: details.tone,
        left_out,
        found_words: Vec::new(),
        language: post.language.clone(),
        change: None,
        is_too_close: false,
        max_letters: None,
        theme: post.theme.clone().filter(|_| post.question_id.is_none()),
        question: post.theme.clone().filter(|_| post.question_id.is_some()),
        example: load_example(state, workspace_id, (post.like_id, post.opening)).await?,
        taken_lines: list_taken_lines(state, workspace_id, post).await?,
    };
    Ok((request, ad.map(|ad| ad.details)))
}

pub async fn save_photos(state: &AppState, product: &PostProduct) -> Vec<String> {
    let images = &state.marketing.images;
    let copies = product.photos.iter().map(|url| images.save_link(url));
    let mut keys: Vec<String> = Vec::new();
    for copy in join_all(copies).await {
        match copy {
            Ok(key) if !keys.contains(&key) => keys.push(key),
            Ok(_) => {}
            Err(error) => tracing::warn!(%error, "A photo of a product was not saved."),
        }
    }
    if let Some(chosen) = product.image_key.clone().filter(|key| is_public_key(key)) {
        keys.retain(|key| *key != chosen);
        keys.insert(0, chosen);
    }
    keys
}

pub async fn save_product_image(state: &AppState, product: &mut PostProduct) {
    let (Some(id), Some(url), None) = (product.id, &product.image_url, &product.image_key) else {
        return;
    };
    let target = ImageTarget {
        kind: ImageOwner::Product,
        id,
        image_url: url.clone(),
    };
    match state.marketing.images.save_one(&target).await {
        Ok(key) => product.image_key = Some(key),
        Err(error) => tracing::warn!(%id, %error, "The picture of a post was not saved."),
    }
}
