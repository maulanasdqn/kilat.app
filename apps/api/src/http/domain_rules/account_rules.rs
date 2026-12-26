use kilat_core::domain::account::Credentials;
use kilat_core::domain::phone::Phone;
use kilat_core::domain::second_step::OwnerProof;
use zod_rs::prelude::*;

use crate::add_body_rules;
use crate::http::body_rules::build_line_rule;
use crate::http::body_rules::build_link_rule;
use crate::http::body_rules::build_name_rule;

const PASSWORD_LIMIT: usize = 200;
const CODE_LIMIT: usize = 20;

add_body_rules! {
    Credentials => object()
        .field("email", build_name_rule())
        .field("password", string().max(PASSWORD_LIMIT));
    OwnerProof => object()
        .optional_field("password", string().max(PASSWORD_LIMIT))
        .optional_field("code", string().max(CODE_LIMIT));
    Phone => object()
        .field("address", build_link_rule())
        .field("public_key", build_line_rule())
        .field("secret", build_line_rule());
}
