use kilat_core::application::billing_move::PlanMove;
use kilat_core::domain::brand_profile::BrandDetails;
use kilat_core::domain::post::ChangeRequest;
use kilat_core::domain::post_result::ResultNumbers;
use zod_rs::prelude::*;

use crate::add_body_rules;
use crate::http::body_rules::build_count_rule;
use crate::http::body_rules::build_line_rule;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::body_rules::build_name_list;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::build_uuid_rule;
use crate::http::body_rules::build_whole_rule;
use crate::http::body_rules::LIST_LIMIT;

pub fn add_word_fields(rules: ObjectSchema) -> ObjectSchema {
    rules
        .optional_field("first_line", build_line_rule())
        .optional_field("text", build_long_rule())
        .optional_field("last_line", build_line_rule())
}

pub fn build_word_rules() -> ObjectSchema {
    add_word_fields(object())
}

pub fn build_card_rules() -> ObjectSchema {
    object()
        .field("large", build_line_rule())
        .optional_field("small", build_line_rule())
        .field("color", build_name_rule())
        .optional_field("image_key", build_link_rule())
}

pub fn build_scene_rules() -> ObjectSchema {
    object()
        .optional_field("id", build_uuid_rule())
        .field("words", build_long_rule())
        .optional_field("image_key", build_link_rule())
        .optional_field("seconds", build_count_rule())
}

pub fn build_day_rules() -> ObjectSchema {
    object()
        .field("id", build_uuid_rule())
        .field("date", build_name_rule())
        .field("time", build_name_rule())
}

fn build_proof_rules() -> ObjectSchema {
    object()
        .field("fact", build_line_rule())
        .field("link", build_link_rule())
}

fn build_fact_rules() -> ObjectSchema {
    object()
        .optional_field("way_to_buy", build_line_rule())
        .optional_field("price", build_line_rule())
        .optional_field("others", array(build_line_rule()).max(LIST_LIMIT))
        .optional_field("links", array(build_proof_rules()).max(LIST_LIMIT))
}

add_body_rules! {
    BrandDetails => object()
        .optional_field("name", build_name_rule())
        .optional_field("website", build_link_rule())
        .optional_field("offer", build_long_rule())
        .optional_field("buyers", build_long_rule())
        .optional_field("language", build_name_rule())
        .optional_field("tone", build_line_rule())
        .optional_field("logo_url", build_link_rule())
        .optional_field("colors", build_name_list())
        .optional_field("product_types", build_name_list())
        .optional_field("own_words", array(build_line_rule()).max(LIST_LIMIT))
        .optional_field("left_out", array(build_line_rule()).max(LIST_LIMIT))
        .optional_field("facts", build_fact_rules())
        .optional_field("is_service", boolean());
    ChangeRequest => object().optional_field("wish", build_long_rule());
    ResultNumbers => object()
        .field("views", build_whole_rule())
        .optional_field("likes", build_whole_rule())
        .optional_field("comments", build_whole_rule())
        .optional_field("shares", build_whole_rule());
    PlanMove => object()
        .field("cents_today", build_whole_rule())
        .field("at", build_name_rule())
        .field("next_bill_at", build_name_rule())
        .field("is_now", boolean());
}
