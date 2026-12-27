use serde_json::json;
use serde_json::Value;

use super::*;

fn build_row(place: usize, state: &str) -> Value {
    let time =
        json!({ "date": "2026-12-28", "day": "Monday", "time": "18:00", "zone_name": "New York" });
    let is_failed = state == "failed";
    json!({ "place": place, "state": state, "title": "Fresh beans", "post_id": null,
        "image_key": null, "image_url": null, "problem": is_failed.then_some("kilat could not write"),
        "time": if is_failed { Value::Null } else { time }, "is_planned": false })
}

fn build_batch(states: &[&str], is_running: bool) -> PostBatch {
    let rows = states.iter().enumerate();
    let rows: Vec<Value> = rows.map(|(place, state)| build_row(place, state)).collect();
    let ready = states.iter().filter(|state| **state == "ready").count();
    let batch = json!({ "is_running": is_running, "ready": ready, "can_mail": true, "rows": rows });
    serde_json::from_value(batch).expect("The batch is not valid.")
}

#[test]
fn format_running_batch() {
    let batch = build_batch(&["ready", "ready", "writing", "next"], true);
    assert_eq!(format_batch_title(&batch), "2 of 4 posts are ready");
    let detail = "You can leave this page. We email you when all 4 are ready";
    assert_eq!(format_batch_detail(&batch).as_deref(), Some(detail));
    let lines: Vec<String> = batch.rows.iter().map(format_row_line).collect();
    assert_eq!(lines[1..], ["Monday, 18:00", "kilat writes it now", "Next"]);
    assert_eq!(format_read_label(&batch), Some("Read the first post"));
}

#[test]
fn format_ended_batch() {
    let batch = build_batch(&["ready", "ready"], false);
    assert_eq!(format_batch_title(&batch), "Your 2 posts are ready");
    let mut planned = batch.clone();
    planned
        .rows
        .iter_mut()
        .for_each(|row| row.is_planned = true);
    let detail = format_batch_detail(&planned);
    assert_eq!(detail.as_deref(), Some("Each one has a day now"));
    let batch = build_batch(&["ready", "failed"], false);
    assert_eq!(format_batch_title(&batch), "1 of 2 posts is ready");
    let detail = "You used no credits for the post that did not work";
    assert_eq!(format_batch_detail(&batch).as_deref(), Some(detail));
    assert_eq!(format_row_line(&batch.rows[1]), "kilat could not write");
    let batch = build_batch(&["failed", "failed"], false);
    assert_eq!(
        format_batch_title(&batch),
        "kilat could not write your posts"
    );
    assert_eq!(format_read_label(&batch), None);
}

fn build_wait(brands: usize, open: usize) -> BatchWait {
    BatchWait {
        count: 1,
        open,
        credits: 74,
        brands,
        stop: Some(WriteStop::Credits),
        opens_at: Some("2027-01-25T10:00:00Z".to_string()),
        ..BatchWait::default()
    }
}

#[test]
fn format_waiting_batch() {
    let batch = build_batch(&["ready", "ready", "waiting"], false);
    assert_eq!(format_batch_title(&batch), "2 of 3 posts are ready");
    let detail = "Read each one, then choose when it goes out";
    assert_eq!(format_batch_detail(&batch).as_deref(), Some(detail));
    let batch = build_batch(&["ready", "waiting"], false);
    let detail = "Read it, then choose when it goes out";
    assert_eq!(format_batch_detail(&batch).as_deref(), Some(detail));
    let batch = build_batch(&["waiting", "waiting"], false);
    assert_eq!(format_batch_title(&batch), "2 posts wait for credits");
    assert_eq!(format_batch_detail(&batch), None);
    let mut batch = build_batch(&["ready", "writing", "waiting"], true);
    batch.can_mail = true;
    let detail = "You can leave this page. We email you when it is ready";
    assert_eq!(format_batch_detail(&batch).as_deref(), Some(detail));
}

#[test]
fn format_credit_lines() {
    let line = format_wait_line(&build_wait(2, 0));
    let wanted = "Your 2 brands used the credits of this month. New credits come on January 25";
    assert!(line.starts_with(wanted), "{line}");
    let line = format_wait_line(&build_wait(1, 0));
    assert!(line.starts_with("You used the credits of this month"));
    let trial = BatchWait {
        opens_at: None,
        owner: Some("sam@example.com".to_string()),
        ..build_wait(1, 0)
    };
    let wanted = "Your credits are too low for one more post. sam@example.com can add credits";
    assert_eq!(format_wait_line(&trial), wanted);
    let wait = build_wait(2, 1);
    assert_eq!(format_wait_line(&wait), "You have credits for 1 post now");
    assert_eq!(format_write_label(&wait), "Write 1 post, 74 credits");
    let wait = BatchWait {
        cards: 1,
        credits: 222,
        ..build_wait(2, 2)
    };
    let line = "You have credits for 1 post and 1 carousel now";
    assert_eq!(format_wait_line(&wait), line);
    let label = "Write 1 post and 1 carousel, 222 credits";
    assert_eq!(format_write_label(&wait), label);
}
