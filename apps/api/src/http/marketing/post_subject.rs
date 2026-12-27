use kilat_core::domain::brand_subject::{BrandSubject, SubjectWords};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::post_picture::PostPicture;
use kilat_core::domain::shop::ShopReader;
use uuid::Uuid;

use super::post_pictures::find_picture_type;
use super::post_products::{OwnProducts, PRODUCT_EMPTY};
use crate::http::AppState;

const PICTURE_LOST: &str = "We could not get this picture. Choose another one.";
const MOST_TRIES: usize = 3;

pub async fn save_web_picture(
    state: &AppState,
    (subject, key): (&BrandSubject, &str),
) -> Result<(), DomainError> {
    let media = &state.marketing.media;
    let Some(url) = subject.find_site_link(key) else {
        return Ok(());
    };
    if media.find_object(key).await?.is_some() {
        return Ok(());
    }
    let found = state.marketing.brand_state.site_pictures.fetch_picture(url);
    let found = found.await.inspect_err(|error| {
        tracing::warn!(%error, "A picture of a website was not saved.");
    });
    let picture = found.ok().and_then(|picture| {
        let content_type = find_picture_type(&picture.bytes)?.to_string();
        Some(MediaObject {
            content_type,
            ..picture
        })
    });
    let lost = || DomainError::InvalidInput(PICTURE_LOST.to_string());
    media.save_object(key, &picture.ok_or_else(lost)?).await
}

fn build_words((old, shown): (&SubjectWords, &SubjectWords), title: &str) -> SubjectWords {
    let is_same = shown.text == title;
    let text = if is_same { &old.text } else { title };
    SubjectWords {
        text: text.to_string(),
        price: String::new(),
        example: old.example.clone(),
    }
}

pub async fn save_own_subject(
    state: &AppState,
    reader: ShopReader,
    (product, has_no_price): (PostProduct, bool),
) -> Result<PostProduct, DomainError> {
    let brands = &state.marketing.brands;
    let profile = brands.find_brand(reader.workspace_id).await?;
    if let Some(key) = &product.image_key {
        save_web_picture(state, (&profile.subject, key)).await?;
    }
    let key = product.image_key.as_ref();
    let own_key = key.filter(|key| profile.subject.find_site_link(key).is_none());
    let old = profile.subject.words.clone();
    let shown = profile.subject.build_shown(&profile.details).words;
    let words = build_words((&old, &shown), &product.title);
    if words != old {
        brands.save_subject(reader.workspace_id, &words).await?;
    }
    let mut price = profile.details.build_safe_facts().price;
    if has_no_price && !price.is_empty() {
        price.clear();
        let mut details = profile.details;
        details.facts.price.clear();
        brands.save_details(reader.workspace_id, &details).await?;
    }
    if let Some(key) = own_key {
        brands
            .save_subject_picture(reader.workspace_id, key)
            .await?;
    }
    Ok(PostProduct {
        description: SubjectWords { price, ..words }.format_price(),
        ..product
    })
}

pub async fn load_brand_pictures(
    state: &AppState,
    (workspace_id, subject): (Uuid, &BrandSubject),
) -> Result<Vec<PostPicture>, DomainError> {
    let posts = &state.marketing.posts.find_service()?.posts;
    Ok(subject.list_pictures(&posts.list_posts(workspace_id).await?))
}

pub async fn find_first_product(
    state: &AppState,
    workspace_id: Uuid,
    (own, wanted): (OwnProducts, Option<&str>),
) -> Result<PostProduct, DomainError> {
    let subject = &own.subject;
    if let Some(product) = own.products.into_iter().next() {
        return Ok(product);
    }
    let mut rows = load_brand_pictures(state, (workspace_id, subject)).await?;
    let posts = &state.marketing.posts.find_service()?.posts;
    let batch = posts.find_batch(workspace_id).await?;
    let taken = batch.map(|batch| batch.list_open_pictures());
    let taken = taken.unwrap_or_default();
    rows.sort_by_key(|row| {
        let is_wanted = Some(row.image_key.as_str()) == wanted;
        (!is_wanted, taken.contains(&row.image_key))
    });
    let mut problem = DomainError::InvalidInput(PRODUCT_EMPTY.to_string());
    for row in rows.into_iter().take(MOST_TRIES) {
        let saved = save_web_picture(state, (subject, &row.image_key)).await;
        let picture = PostPicture {
            image_url: None,
            ..row
        };
        match (saved, subject.build_product(&picture)) {
            (Ok(()), Some(product)) => return Ok(product),
            (Err(error), _) => problem = error,
            _ => {}
        }
    }
    Err(problem)
}
