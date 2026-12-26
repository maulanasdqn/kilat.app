use kilat_core::domain::entity_ext::CrawlRequest;
use zod_rs::prelude::*;

use crate::add_body_rules;
use crate::http::body_rules::build_count_rule;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::body_rules::build_name_list;
use crate::http::body_rules::build_name_rule;

pub fn add_scrape_fields(rules: ObjectSchema) -> ObjectSchema {
    rules
        .field("url", build_link_rule())
        .optional_field("extract", build_name_list())
        .optional_field("script", build_long_rule())
        .optional_field("wait_for_api", build_link_rule())
        .optional_field("screenshot", boolean())
        .optional_field("include_html", boolean())
        .optional_field("wait_ms", build_count_rule())
        .optional_field("headful", boolean())
        .optional_field("geo", build_name_rule())
}

add_body_rules! {
    CrawlRequest => object()
        .field("start_url", build_link_rule())
        .optional_field("max_pages", build_count_rule())
        .optional_field("max_depth", build_count_rule())
        .optional_field("extract", build_name_list())
        .optional_field("screenshot", boolean())
        .optional_field("include_html", boolean())
        .optional_field("geo", build_name_rule());
}
