use serde_json::json;

use super::*;

#[test]
fn write_proof_of_owner() {
    let password = serde_json::to_value(OwnerProof::Password("beans".to_string()));
    assert_eq!(password.ok(), Some(json!({ "password": "beans" })));
    let code = serde_json::to_value(OwnerProof::Code("123456".to_string()));
    assert_eq!(code.ok(), Some(json!({ "code": "123456" })));
}

#[test]
fn read_step_and_devices() {
    let step = json!({ "is_open": true, "started_at": null, "spare_codes": 0 });
    let step = serde_json::from_value::<SecondStep>(step).ok();
    assert_eq!(step.and_then(|step| step.started_at), None);
    let device = json!({ "id": "a1", "name": null, "is_this": true, "seen_at": "2026-12-26T02:00:00.123456Z" });
    let device = serde_json::from_value::<Device>(device).ok();
    assert!(device.is_some_and(|device| device.is_this));
}
