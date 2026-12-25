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
            "is_confirmed": true, "is_closed": false, "has_second_step": false,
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

fn build_waiting(change: impl Fn(&mut OldWorkspace)) -> MoveReport {
    let mut old = build_old(3);
    change(&mut old);
    MoveReport::build(ONE_PERSON, &[old])
}

#[test]
fn wait_for_own_channel() {
    let report = build_waiting(|old| old.waiting.own_channels = 1);
    assert!(report.is_equal());
    let text = report.format_lines();
    assert!(text.contains("1 workspaces with 1 people have a channel that posts by itself"));
    assert!(text.contains("0 workspaces moved and 1 wait."));
    assert!(!text.contains("drafts did not move"));
}

#[test]
fn wait_for_second_step() {
    let report = build_waiting(|old| old.people[0].has_second_step = true);
    assert!(report.is_equal());
    assert_eq!(report.second_steps.people, 1);
    assert_eq!(report.own_channels.workspaces, 0);
}

#[test]
fn count_closed_workspace() {
    let only_closed = OldTotal {
        people: 0,
        ..ONE_PERSON
    };
    let mut old = build_old(0);
    old.people[0].is_closed = true;
    let report = MoveReport::build(only_closed, &[old]);
    assert!(report.is_equal());
    assert_eq!(report.total.closed_workspaces, 1);
}

#[test]
fn count_new_trials() {
    let text = build_report(0).format_lines();
    assert!(text.contains("1 workspaces never used credits and get a new trial"));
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
