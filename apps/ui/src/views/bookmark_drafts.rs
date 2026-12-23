use crate::api::ad_types::Ad;
use crate::api::folder_types::BookmarkDraft;
use crate::api::shop_types::ShopSummary;
use crate::api::types::Product;
use crate::views::ad_list::find_ad_image;

pub fn build_shop_bookmark(shop: &ShopSummary) -> BookmarkDraft {
    BookmarkDraft {
        kind: "shop",
        target_id: shop.id.clone(),
        title: shop.name.clone(),
        image_url: shop
            .top_products
            .iter()
            .find_map(|product| product.image_url.clone()),
        link: Some(format!("https://{}", shop.domain)),
    }
}

pub fn build_ad_bookmark(ad: &Ad) -> BookmarkDraft {
    let brand = ad.brand.clone().filter(|name| !name.trim().is_empty());
    BookmarkDraft {
        kind: "ad",
        target_id: ad.id.clone(),
        title: brand.unwrap_or_else(|| ad.title.clone()),
        image_url: find_ad_image(ad),
        link: Some(ad.source_url.clone()),
    }
}

pub fn build_product_bookmark(product: &Product) -> BookmarkDraft {
    BookmarkDraft {
        kind: "product",
        target_id: product.id.clone(),
        title: product.title.clone(),
        image_url: product.image_url.clone(),
        link: Some(product.source_url.clone()),
    }
}

#[cfg(test)]
#[path = "bookmark_drafts_tests.rs"]
mod tests;
