use serde_json::json;

use super::*;

#[test]
fn accept_hyphen_uuid() {
    let rules = object().field("id", build_uuid_rule());
    let body = json!({ "id": "67e55044-10b1-426f-9247-bb680e5fe0c8" });
    assert!(validate_rules(&rules, &body).is_ok());
}

#[test]
fn accept_simple_uuid() {
    let rules = object().field("id", build_uuid_rule());
    let body = json!({ "id": "67e5504410b1426f9247bb680e5fe0c8" });
    assert!(validate_rules(&rules, &body).is_ok());
}

#[test]
fn reject_wrong_uuid() {
    let rules = object().field("id", build_uuid_rule());
    let message = validate_rules(&rules, &json!({ "id": "abc" })).unwrap_err();
    assert!(message.contains("id"));
}

#[test]
fn accept_empty_options() {
    let rules = object().optional_field("note", build_name_rule());
    assert!(validate_rules(&rules, &json!({})).is_ok());
    assert!(validate_rules(&rules, &json!({ "note": null })).is_ok());
}

#[test]
fn accept_unknown_keys() {
    let rules = object().field("name", build_name_rule());
    let body = json!({ "name": "kilat", "kind": "ad" });
    assert!(validate_rules(&rules, &body).is_ok());
}

#[test]
fn reject_long_name() {
    let rules = object().field("name", build_name_rule());
    let body = json!({ "name": "a".repeat(NAME_LIMIT + 1) });
    assert!(validate_rules(&rules, &body).is_err());
}

#[test]
fn validate_top_list() {
    let rules = array(object().field("title", build_name_rule())).max(LIST_LIMIT);
    assert!(validate_rules(&rules, &json!([{ "title": "a" }])).is_ok());
    assert!(validate_rules(&rules, &json!([{ "title": 1 }])).is_err());
}

#[test]
fn reject_number_outside_range() {
    let rules = object().field("priority", build_range_rule(-1.0, 1.0));
    assert!(validate_rules(&rules, &json!({ "priority": 2 })).is_err());
    assert!(validate_rules(&rules, &json!({ "priority": 1 })).is_ok());
}
