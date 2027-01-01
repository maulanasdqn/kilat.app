use chrono::Utc;

use super::row_page::build_page;
use crate::domain::list_page::ItemPage;
use crate::domain::marketing::Product;
use crate::domain::product_list::{build_product_age, select_sort, sort_products, ProductFilter};

fn is_text_match(product: &Product, filter: &ProductFilter) -> bool {
    let details = &product.details;
    let texts = [Some(details.title.as_str()), details.shop_name.as_deref()];
    filter.list.is_text_match(&texts)
}

fn is_match(product: &Product, filter: &ProductFilter) -> bool {
    let details = &product.details;
    filter.list.is_source_match(&details.source)
        && (is_text_match(product, filter) || filter.is_niche_best(product))
        && filter.is_launch_match(details.launched_at)
        && filter.is_product_match(product)
}

pub fn build_product_page(mut rows: Vec<&Product>, filter: &ProductFilter) -> ItemPage<Product> {
    let now = Utc::now();
    rows.retain(|row| is_match(row, filter));
    let named: Vec<&Product> = rows
        .iter()
        .copied()
        .filter(|row| is_text_match(row, filter))
        .collect();
    let first = if named.is_empty() { &rows } else { &named };
    let sort = select_sort(first, filter.sort, now);
    rows.retain(|row| sort.is_row_match(row, now));
    sort_products(&mut rows, sort);
    if filter.has_place_order(sort) {
        rows.sort_by_key(|row| {
            let place = row.details.sales_rank;
            place.filter(|_| !is_text_match(row, filter))
        });
    }
    rows.sort_by_key(|row| (filter.is_late(row), !is_text_match(row, filter)));
    if let Some(fit) = &filter.fit {
        rows.sort_by_key(|row| !fit.is_followed(row));
    }
    let mut page = build_page(rows, &filter.list);
    for product in &mut page.items {
        product.age_days = build_product_age(product.details.launched_at, now);
    }
    page
}
