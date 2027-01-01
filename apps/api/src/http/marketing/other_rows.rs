use kilat_core::domain::list_page::ItemPage;
use kilat_core::domain::marketing::Product;
use kilat_core::domain::product_list::ProductFilter;
use kilat_core::domain::shop::{list_domain_forms, ShopReader};
use kilat_core::domain::shop_list::{ShopFilter, ShopSummary};

use super::super::product_choices::find_own_shop;
use crate::http::error::ApiResult;
use crate::http::AppState;

pub async fn add_niche_shops(
    state: &AppState,
    reader: ShopReader,
    filter: &ProductFilter,
) -> ApiResult<ProductFilter> {
    let shops = &state.marketing.shops;
    let found = shops.list_niche_shops(reader.catalog_id, &filter.list);
    Ok(ProductFilter {
        niche_shops: found.await?,
        ..filter.clone()
    })
}

pub async fn find_other_products(
    state: &AppState,
    reader: ShopReader,
    filter: &ProductFilter,
) -> ApiResult<ItemPage<Product>> {
    let repository = &state.marketing.repository;
    let filter = &add_niche_shops(state, reader, filter).await?;
    if filter.list.search.is_some() {
        let own = find_own_shop(state, reader).await?;
        if let Some((shop, _)) = own {
            let others = ProductFilter {
                hidden_shop: Some(shop.id),
                ..filter.clone()
            };
            let page = repository.list_products(reader.catalog_id, &others).await?;
            if page.total > 0 {
                return Ok(page);
            }
        }
    }
    Ok(repository.list_products(reader.catalog_id, filter).await?)
}

pub async fn find_other_shops(
    state: &AppState,
    reader: ShopReader,
    filter: &ShopFilter,
) -> ApiResult<ItemPage<ShopSummary>> {
    let marketing = &state.marketing;
    if filter.list.search.is_some() {
        let profile = marketing.brands.find_brand(reader.workspace_id).await?;
        if let Some(website) = profile.details.website {
            let others = ShopFilter {
                hidden_domains: list_domain_forms(&website),
                ..filter.clone()
            };
            let page = marketing.shops.list_shops(reader, &others).await?;
            if page.total > 0 {
                return Ok(page);
            }
        }
    }
    Ok(marketing.shops.list_shops(reader, filter).await?)
}
