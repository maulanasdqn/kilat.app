use kilat_core::domain::brand_subject::SubjectWords;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::post::PostProduct;
use kilat_core::domain::shop::ShopReader;

use crate::http::AppState;

pub async fn save_own_subject(
    state: &AppState,
    reader: ShopReader,
    (product, has_no_price): (PostProduct, bool),
) -> Result<PostProduct, DomainError> {
    let brands = &state.marketing.brands;
    let profile = brands.find_brand(reader.workspace_id).await?;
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
