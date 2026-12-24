use super::*;

const ONE_PERSON: OldTotal = OldTotal {
    workspaces: 1,
    people: 1,
    closed_workspaces: 0,
    closed_people: 0,
    people_alone: 0,
    odd_plans: 0,
};

fn build_old(drafts: i64) -> OldWorkspace {
    let row = serde_json::json!({
        "id": Uuid::from_u128(1), "time_zone": "UTC", "created_at": "2026-11-02T08:00:00Z",
        "people": [{"id": "a", "email": "mara@example.com", "password_hash": null,
            "is_confirmed": true, "is_closed": false, "has_second_step": true,
            "created_at": "2026-11-02T08:00:00Z"}],
        "waiting": {"drafts": drafts}
    });
    serde_json::from_value(row).expect("The old workspace did not load.")
}

fn build_report(drafts: i64) -> MoveReport {
    let old = build_old(drafts);
    let mut report = MoveReport::build(ONE_PERSON, std::slice::from_ref(&old));
    report.add_moved(&old, old.count_numbers());
    report
}

#[test]
fn accept_equal_numbers() {
    let report = build_report(0);
    assert!(report.is_equal());
    let text = report.format_lines();
    assert!(text.contains("The move is complete."));
    assert!(text.contains("1 people have no password"));
}

#[test]
fn reject_missing_drafts() {
    let report = build_report(3);
    assert!(!report.is_equal());
    let text = report.format_lines();
    assert!(text.contains("- 3 drafts did not move"));
    assert!(text.contains("The move is NOT complete."));
}

#[test]
fn reject_lost_person() {
    let mut report = MoveReport::build(ONE_PERSON, &[]);
    report.moved_workspaces = 1;
    assert!(!report.is_equal());
}

#[test]
fn hide_private_words() {
    let mut report = build_report(0);
    report.stopped.push((Uuid::nil(), StoppedMove::EmailInUse));
    let text = report.format_lines();
    assert!(text.contains("an email in it has a kilat account"));
    assert!(!text.contains("mara"));
}
