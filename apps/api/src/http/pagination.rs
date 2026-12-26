use paginator_axum::PaginatedJson;
use paginator_rs::PaginatorResponse;
use paginator_rs::PaginatorResponseMeta;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageCount {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct PageMetaDoc {
    pub page: u32,
    pub per_page: u32,
    pub total: Option<u32>,
    pub total_pages: Option<u32>,
    pub has_next: bool,
    pub has_prev: bool,
}

fn to_count(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

pub fn build_page_meta(count: PageCount) -> PaginatorResponseMeta {
    PaginatorResponseMeta::new(
        to_count(count.page),
        to_count(count.per_page),
        to_count(count.total),
    )
}

pub fn build_page_reply<T: Serialize>(items: Vec<T>, count: PageCount) -> PaginatedJson<T> {
    PaginatedJson::from_response(PaginatorResponse {
        data: items,
        meta: build_page_meta(count),
    })
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct PaginatedAdvertisers {
    pub data: Vec<kilat_core::domain::ad_list::Advertiser>,
    pub meta: PageMetaDoc,
}

#[cfg(test)]
#[path = "pagination_tests.rs"]
mod tests;
