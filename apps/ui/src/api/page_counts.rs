use paginator_rs::PaginatorResponseMeta;

pub trait PageCounts {
    fn page_number(&self) -> i64;
    fn page_size(&self) -> i64;
    fn total_count(&self) -> i64;
    fn page_count(&self) -> i64;
}

impl PageCounts for PaginatorResponseMeta {
    fn page_number(&self) -> i64 {
        i64::from(self.page)
    }

    fn page_size(&self) -> i64 {
        i64::from(self.per_page)
    }

    fn total_count(&self) -> i64 {
        self.total.map_or(0, i64::from)
    }

    fn page_count(&self) -> i64 {
        self.total_pages.map_or(0, i64::from)
    }
}
