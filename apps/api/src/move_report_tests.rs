use super::*;

const ONE_PERSON: OldTotal = OldTotal {
    workspaces: 1,
    people: 1,
    closed_workspaces: 0,
    closed_people: 0,
    people_alone: 0,
    odd_plans: 0,
};

fn build_old(count: usize) -> OldWorkspace {
    let draft = serde_json::json!({
        "id": Uuid::from_u128(2), "kind": "linkedin", "title": "Fresh beans", "text": "We roast.",
        "files": ["a.png"], "created_at": "2026-12-01T10:00:00Z",
    });
    let row = serde_json::json!({
        "id": Uuid::from_u128(1), "time_zone": "UTC", "created_at": "2026-11-02T08:00:00Z",
        "people": [{"id": "a", "email": "mara@example.com", "password_hash": null,
            "is_confirmed": true, "is_closed": false, "has_second_step": false,
            "created_at": "2026-11-02T08:00:00Z"}],
        "waiting": {"empty_drafts": 1, "archived_drafts": 3},
        "drafts": vec![draft; count]
    });
    serde_json::from_value(row).expect("The old workspace did not load.")
}

fn build_report(count: usize) -> MoveReport {
    let old = build_old(count);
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
    assert!(text.contains("1 drafts have no words in them"));
    assert!(text.contains("3 drafts from the archive are only in the download"));
}

#[test]
fn reject_missing_file() {
    let old = build_old(3);
    let mut report = MoveReport::build(ONE_PERSON, std::slice::from_ref(&old));
    let numbers = old.count_numbers();
    assert_eq!((numbers.drafts, numbers.files), (3, 3));
    report.add_moved(
        &old,
        MoveNumbers {
            files: 2,
            ..numbers
        },
    );
    report.lost_files.push("content/a.png".to_string());
    assert!(!report.is_equal());
    let text = report.format_lines();
    assert!(text.contains("The folder has no file content/a.png"));
    assert!(text.contains("the numbers are different"));
    assert!(text.contains("The move is NOT complete."));
}

#[test]
fn wait_for_missing_place() {
    let report = build_waiting(|old| {
        let post = serde_json::json!({
            "channel": "ghost", "is_out": false, "at": "2026-12-28T10:00:00Z", "planned_by": null,
        });
        let post = serde_json::from_value(post).expect("The planned post did not load.");
        old.drafts[0].posts.push(post);
    });
    assert!(report.is_equal());
    let text = report.format_lines();
    assert!(text.contains("a planned post for a channel that kilat does not have"));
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
    assert!(!text.contains("drafts have no words"));
}

#[test]
fn move_coded_person() {
    let mut old = build_old(0);
    old.people[0].has_second_step = true;
    old.people[0].password_hash = Some("00:11".to_string());
    let report = MoveReport::build(ONE_PERSON, &[old]);
    assert_eq!((report.later_workspaces, report.no_password), (0, 1));
    let text = report.format_lines();
    assert!(
        text.contains("1 of the people used a second login step"),
        "{text}"
    );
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
