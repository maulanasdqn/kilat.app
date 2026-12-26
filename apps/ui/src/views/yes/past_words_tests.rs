use serde_json::json;

use super::*;
use crate::api::yes_calls::AskedPost;

const ANA: &str = "ana@example.com";

fn build_past(step: PastStep, is_yours: bool) -> PastAnswer {
    let row: AskedPost = serde_json::from_value(json!({
        "planner": "robin@example.com", "maker": "robin@example.com", "is_yours": is_yours, "post": {
            "id": "a1", "product": { "id": null, "title": "House Blend", "price": null, "currency": "", "image_url": null, "image_key": null }, "state": "ready", "problem": null,
            "words": { "first_line": "Fresh beans", "text": "", "last_line": "" }, "claims": [],
            "used_at": null, "changes_left": 1, "sentence_count": 1,
            "plan": { "places": ["instagram"], "yes": null },
            "plan_time": { "date": "2026-12-28", "day": "tomorrow", "time": "18:00", "zone_name": "New York" },
            "yes_step": "change", "yes_key": "k1",
        },
    }))
    .expect("The row is correct.");
    PastAnswer {
        row,
        step,
        person: Some(ANA.to_string()),
        note: None,
    }
}

#[test]
fn write_lines_of_answer() {
    let find_line = |step| format_past_line(&build_past(step, false));
    assert_eq!(
        find_line(PastStep::Changes),
        "ana@example.com asked for a change before you. We email you when it is ready to read again"
    );
    assert_eq!(
        find_line(PastStep::Given),
        "ana@example.com said yes before you. robin@example.com posts it tomorrow at 18:00"
    );
    assert_eq!(
        find_line(PastStep::Over),
        "It did not go out. robin@example.com can choose a new day. Then we email you again"
    );
    let own = format_past_line(&build_past(PastStep::Over, true));
    assert_eq!(own, "It did not go out. Choose a new day in your week");
}

#[test]
fn write_lost_note() {
    let mut past = build_past(PastStep::Changes, false);
    assert_eq!(format_lost_note(&past), None);
    past.note = Some("No price".to_string());
    assert_eq!(
        format_lost_note(&past).as_deref(),
        Some("We did not send your note: “No price”")
    );
}
