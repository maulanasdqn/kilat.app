use chrono::Utc;

use super::row_page::build_page;
use crate::domain::list_page::ItemPage;
use crate::domain::marketing::Product;
use crate::domain::product_list::{build_product_age, select_sort, sort_products, ProductFilter};

fn is_match(product: &Product, filter: &ProductFilter) -> bool {
    let details = &product.details;
    let texts = [Some(details.title.as_str()), details.shop_name.as_deref()];
    filter.list.is_source_match(&details.source)
        && filter.list.is_text_match(&texts)
        && filter.is_launch_match(details.launched_at)
        && filter.is_product_match(product)
}

pub fn build_product_page(mut rows: Vec<&Product>, filter: &ProductFilter) -> ItemPage<Product> {
    let now = Utc::now();
    rows.retain(|row| is_match(row, filter));
    let sort = select_sort(&rows, filter.sort, now);
    rows.retain(|row| sort.is_row_match(row, now));
    sort_products(&mut rows, sort);
    rows.sort_by_key(|row| filter.is_late(row));
    if let Some(fit) = &filter.fit {
        rows.sort_by_key(|row| !fit.is_followed(row));
    }
    let mut page = build_page(rows, &filter.list);
    for product in &mut page.items {
        product.age_days = build_product_age(product.details.launched_at, now);
    }
    page
}
