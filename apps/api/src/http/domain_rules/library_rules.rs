use kilat_core::domain::board_answer::CommentDraft;
use kilat_core::domain::bookmark::BookmarkDraft;
use kilat_core::domain::bookmark::NoteDraft;
use kilat_core::domain::folder::FolderDraft;
use kilat_core::domain::marketing::AdDraft;
use kilat_core::domain::marketing::ProductDraft;
use zod_rs::prelude::*;

use crate::add_body_rules;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::body_rules::build_name_list;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::build_uuid_rule;
use crate::http::body_rules::build_whole_rule;
use crate::http::body_rules::LIST_LIMIT;

fn build_product_rules() -> ObjectSchema {
    object()
        .field("source", build_name_rule())
        .field("source_url", build_link_rule())
        .field("title", build_long_rule())
        .optional_field("price", build_whole_rule())
        .optional_field("currency", build_name_rule())
        .optional_field("sold_count", build_whole_rule())
        .optional_field("rating", number())
        .optional_field("shop_name", build_name_rule())
        .optional_field("image_url", build_link_rule())
        .optional_field("description", build_long_rule())
        .optional_field("sales_rank", build_whole_rule())
        .optional_field("launched_at", build_name_rule())
}

fn build_ad_rules() -> ObjectSchema {
    object()
        .field("source", build_name_rule())
        .field("source_url", build_link_rule())
        .field("title", build_long_rule())
        .optional_field("brand", build_name_rule())
        .optional_field("body", build_long_rule())
        .optional_field("landing_url", build_link_rule())
        .optional_field("video_url", build_link_rule())
        .optional_field("industry", build_name_rule())
        .optional_field("objective", build_name_rule())
        .optional_field("like_count", build_whole_rule())
        .optional_field("click_rate", number())
        .optional_field("image_url", build_link_rule())
        .optional_field("started_at", build_name_rule())
        .optional_field("platforms", build_name_list())
        .optional_field("call_to_action", build_name_rule())
        .optional_field("last_shown_at", build_name_rule())
        .optional_field("countries", build_name_list())
}

add_body_rules! {
    BookmarkDraft => object()
        .field("target_id", build_uuid_rule())
        .field("title", build_long_rule())
        .optional_field("image_url", build_link_rule())
        .optional_field("link", build_link_rule());
    NoteDraft => object().field("note", build_long_rule());
    FolderDraft => object().field("name", build_name_rule());
    CommentDraft => object()
        .field("bookmark_id", build_uuid_rule())
        .field("visitor_id", build_uuid_rule())
        .optional_field("name", build_name_rule())
        .field("text", build_long_rule());
    Vec<ProductDraft> => array(build_product_rules()).max(LIST_LIMIT);
    Vec<AdDraft> => array(build_ad_rules()).max(LIST_LIMIT);
}
