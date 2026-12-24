use std::collections::BTreeSet;

use uuid::Uuid;

use crate::domain::marketing::Product;
use crate::domain::product_list::ProductFilter;

pub fn list_codes(rows: &[Product], tenant_id: Uuid, filter: &ProductFilter) -> Vec<String> {
    let codes: BTreeSet<String> = rows
        .iter()
        .filter(|row| row.tenant_id == tenant_id)
        .filter(|row| filter.list.is_source_match(&row.details.source))
        .filter(|row| filter.is_product_match(row))
        .map(|row| row.details.currency.clone())
        .collect();
    codes.into_iter().collect()
}
