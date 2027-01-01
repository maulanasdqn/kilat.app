use kilat_core::domain::email_words::EmailWords;
use kilat_core::domain::project::{PartDraft, ProjectDraft};
use kilat_core::domain::project_card::CardChange;
use zod_rs::prelude::*;

use crate::add_body_rules;
use crate::http::body_rules::build_count_rule;
use crate::http::body_rules::build_day_rule;
use crate::http::body_rules::build_line_rule;
use crate::http::body_rules::build_long_rule;
use crate::http::body_rules::build_name_rule;
use crate::http::body_rules::build_uuid_list;
use crate::http::body_rules::build_uuid_rule;
use crate::http::body_rules::LIST_LIMIT;
use crate::http::projects::cards::{CardPlace, CardStart};
use crate::http::projects::companies::add::CompanyDraft;
use crate::http::projects::companies::many::{CompanyList, CompanySearch};
use crate::http::projects::emails::sent::FollowDay;
use crate::http::projects::emails::wish::EmailWish;
use crate::http::projects::emails::PostalAddress;
use crate::http::projects::events::NoteDraft;
use crate::http::projects::parts::StatusPlace;
use crate::http::projects::views::ViewChoice;
use crate::http::projects::{ProjectChange, ProjectShelf};

fn build_company_rules() -> ObjectSchema {
    object()
        .field("title", build_name_rule())
        .field("website", build_line_rule())
        .field("email", build_name_rule())
}

fn build_word_rules() -> ObjectSchema {
    object()
        .field("subject", build_line_rule())
        .field("text", build_long_rule())
}

fn build_card_rules() -> ObjectSchema {
    object()
        .optional_field("text", build_long_rule())
        .optional_field("priority", build_name_rule())
        .optional_field("label_ids", build_uuid_list())
        .optional_field("person_id", build_uuid_rule())
        .optional_field("contact", build_name_rule())
        .optional_field("email", build_name_rule())
        .optional_field("website", build_line_rule())
        .optional_field("shop_id", build_uuid_rule())
        .optional_field("value", build_count_rule())
        .optional_field("day", build_day_rule())
}

add_body_rules! {
    ProjectDraft => object()
        .field("name", build_name_rule())
        .field("short_name", build_name_rule())
        .field("template", build_name_rule());
    ProjectChange => object().field("name", build_name_rule());
    NoteDraft => object().field("text", build_long_rule());
    EmailWish => object()
        .optional_field("is_in_us", boolean())
        .optional_field("website", build_line_rule())
        .optional_field("words", build_word_rules());
    EmailWords => build_word_rules();
    FollowDay => object().field("day", build_day_rule());
    PostalAddress => object().field("address", build_line_rule());
    ProjectShelf => object().field("is_archived", boolean());
    PartDraft => object()
        .field("name", build_name_rule())
        .field("color", build_name_rule());
    ViewChoice => object().field("view", build_name_rule());
    StatusPlace => object().field("place", build_count_rule());
    CardStart => build_card_rules()
        .optional_field("main_id", build_uuid_rule())
        .field("title", build_name_rule())
        .field("status_id", build_uuid_rule());
    CardChange => build_card_rules().optional_field("title", build_name_rule());
    CompanyDraft => object()
        .field("project_id", build_uuid_rule())
        .field("title", build_name_rule())
        .field("website", build_line_rule())
        .field("email", build_name_rule());
    CompanySearch => object()
        .field("website", build_line_rule());
    CompanyList => object()
        .field("companies", array(build_company_rules()).max(LIST_LIMIT));
    CardPlace => object()
        .field("status_id", build_uuid_rule())
        .field("place", build_count_rule());
}
