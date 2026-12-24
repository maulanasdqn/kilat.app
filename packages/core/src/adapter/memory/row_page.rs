use crate::domain::list_page::{ItemPage, ListFilter};

pub fn to_limit(limit: i64) -> usize {
    usize::try_from(limit).unwrap_or(0)
}

pub fn build_page<T: Clone>(rows: Vec<&T>, filter: &ListFilter) -> ItemPage<T> {
    let total = i64::try_from(rows.len()).unwrap_or(i64::MAX);
    let items = rows
        .into_iter()
        .skip(to_limit(filter.offset()))
        .take(to_limit(filter.per_page))
        .cloned()
        .collect();
    ItemPage { items, total }
}
