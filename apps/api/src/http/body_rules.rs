use serde_json::Value;
use zod_rs::prelude::*;

use super::valid_json::format_issues;

pub const UUID_PATTERN: &str = r"^(urn:uuid:)?\{?[0-9a-fA-F]{8}-?[0-9a-fA-F]{4}-?[0-9a-fA-F]{4}-?[0-9a-fA-F]{4}-?[0-9a-fA-F]{12}\}?$";
const DAY_PATTERN: &str = r"^[0-9]{4}-[0-9]{2}-[0-9]{2}$";
pub const NAME_LIMIT: usize = 500;
pub const LINE_LIMIT: usize = 5_000;
pub const TEXT_LIMIT: usize = 100_000;
pub const LINK_LIMIT: usize = 16_384;
pub const LIST_LIMIT: usize = 1_000;

pub fn validate_rules<T: std::fmt::Debug>(
    schema: &impl Schema<T>,
    body: &Value,
) -> Result<(), String> {
    schema
        .validate(body)
        .map(|_| ())
        .map_err(|issues| format_issues(&issues.to_string()))
}

pub fn build_uuid_rule() -> StringSchema {
    string().regex(UUID_PATTERN)
}

pub fn build_day_rule() -> StringSchema {
    string().regex(DAY_PATTERN)
}

pub fn build_name_rule() -> StringSchema {
    string().max(NAME_LIMIT)
}

pub fn build_line_rule() -> StringSchema {
    string().max(LINE_LIMIT)
}

pub fn build_long_rule() -> StringSchema {
    string().max(TEXT_LIMIT)
}

pub fn build_link_rule() -> StringSchema {
    string().max(LINK_LIMIT)
}

pub fn build_whole_rule() -> NumberSchema {
    number().int()
}

pub fn build_count_rule() -> NumberSchema {
    number().int().nonnegative()
}

pub fn build_range_rule(min: f64, max: f64) -> NumberSchema {
    number().int().min(min).max(max)
}

pub fn build_name_list() -> ArraySchema<StringSchema, String> {
    array(build_name_rule()).max(LIST_LIMIT)
}

pub fn build_uuid_list() -> ArraySchema<StringSchema, String> {
    array(build_uuid_rule()).max(LIST_LIMIT)
}

#[macro_export]
macro_rules! add_body_rules {
    ($($name:ty => $schema:expr;)+) => {
        $(
            impl $crate::http::valid_json::RequestSchema for $name {
                fn validate_body(body: &serde_json::Value) -> Result<(), String> {
                    $crate::http::body_rules::validate_rules(&$schema, body)
                }
            }
        )+
    };
}

#[cfg(test)]
#[path = "body_rules_tests.rs"]
mod tests;
