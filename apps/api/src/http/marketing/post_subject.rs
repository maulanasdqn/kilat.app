use kilat_core::domain::brand_subject::{BrandSubject, SubjectWords};
use kilat_core::domain::error::DomainError;
use kilat_core::domain::media::MediaObject;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::shop::ShopReader;

use super::post_pictures::find_picture_type;
use crate::http::AppState;

const PICTURE_LOST: &str = "We could not get this picture. Choose another one.";

async fn save_web_picture(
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
    let old = profile.subject.words.clone();
    let shown = profile.subject.build_shown(&profile.details).words;
    let price = if has_no_price {
        String::new()
    } else {
        old.price.clone()
    };
    let text = if shown.text == product.title {
        old.text.clone()
    } else {
        product.title.clone()
    };
    let words = SubjectWords {
        text,
        price,
        example: old.example.clone(),
    };
    if words != old {
        brands.save_subject(reader.workspace_id, &words).await?;
    }
    if let Some(key) = &product.image_key {
        brands
            .save_subject_picture(reader.workspace_id, key)
            .await?;
    }
    Ok(PostProduct {
        description: words.format_price(),
        ..product
    })
}
