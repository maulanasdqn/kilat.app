use std::collections::BTreeMap;

use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::page_counts::PageCounts;
use crate::api::types::Page;
use crate::ui::list_memory::find_list_rows;
use crate::ui::list_memory::save_list_rows;

const FIRST_PAGE: i64 = 1;

pub type PageRows<T> = BTreeMap<i64, Vec<T>>;

pub fn add_page_rows<T>(rows: &mut PageRows<T>, page: i64, data: Vec<T>) {
    if page <= FIRST_PAGE {
        rows.clear();
    }
    rows.insert(page, data);
}

pub fn build_pile_rows<T: Clone>(rows: &PageRows<T>, page: i64, data: &[T]) -> Vec<T> {
    let earlier = rows
        .range(FIRST_PAGE..page)
        .flat_map(|(_, part)| part.iter());
    earlier.chain(data).cloned().collect()
}

pub struct PagePile<T: 'static> {
    rows: Signal<PageRows<T>>,
}

impl<T: 'static> Clone for PagePile<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for PagePile<T> {}

impl<T: 'static> PartialEq for PagePile<T> {
    fn eq(&self, other: &Self) -> bool {
        self.rows == other.rows
    }
}

impl<T: Clone + 'static> PagePile<T> {
    pub fn build_rows(&self, page: &Page<T>) -> Vec<T> {
        build_pile_rows(&self.rows.read(), page.meta.page_number(), &page.data)
    }
}

pub fn use_page_pile<T: Clone + 'static>(
    answer: Resource<Result<Page<T>, ApiError>>,
    key: Option<Signal<String>>,
) -> PagePile<T> {
    let mut rows = use_signal(|| {
        let saved = key.and_then(|key| find_list_rows::<PageRows<T>>(&key.peek()));
        saved.unwrap_or_default()
    });
    use_effect(move || {
        if let Some(Ok(page)) = &*answer.read() {
            let number = page.meta.page_number();
            add_page_rows(&mut rows.write(), number, page.data.clone());
            if let Some(key) = key {
                save_list_rows(&key.peek(), rows.peek().clone());
            }
        }
    });
    PagePile { rows }
}

#[cfg(test)]
#[path = "page_pile_tests.rs"]
mod tests;
