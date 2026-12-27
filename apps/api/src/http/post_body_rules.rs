use zod_rs::prelude::*;

use crate::add_body_rules;
use crate::http::body_rules::build_line_rule;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::body_rules::build_name_list;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::build_uuid_rule;
use crate::http::marketing::carousels::UseRequest;
use crate::http::marketing::post_create::PostRequest;
use crate::http::marketing::post_plans::PlanRequest;
use crate::http::marketing::post_plans::PostedRequest;

pub fn add_post_fields(rules: ObjectSchema) -> ObjectSchema {
    rules
        .optional_field("ad_id", build_uuid_rule())
        .optional_field("idea", build_long_rule())
        .optional_field("theme", build_line_rule())
        .optional_field("question_id", build_uuid_rule())
        .optional_field("like_id", build_uuid_rule())
        .optional_field("opening", build_name_rule())
        .optional_field("angle", build_name_rule())
        .optional_field("product_id", build_uuid_rule())
        .optional_field("product_text", build_long_rule())
        .optional_field("image_key", build_link_rule())
        .optional_field("has_no_price", boolean())
        .optional_field("is_article", boolean())
        .optional_field("has_cards", boolean())
}

pub fn add_plan_fields(rules: ObjectSchema) -> ObjectSchema {
    rules
        .optional_field("places", build_name_list())
        .optional_field("time", object())
        .optional_field("time_zone", build_name_rule())
        .optional_field("is_half_day", boolean())
}

add_body_rules! {
    PostRequest => add_post_fields(object());
    PlanRequest => add_plan_fields(object());
    PostedRequest => object().field("place", build_name_rule());
    UseRequest => object().field("is_used", boolean());
}
