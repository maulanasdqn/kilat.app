use chrono::{Duration, Utc};
use serde_json::{json, Value};

use super::*;
use crate::domain::old_account::OldCredits;

fn build_draft(title: &str, files: &[&str]) -> Value {
    json!({ "id": uuid::Uuid::new_v4(), "kind": "linkedin", "title": title, "text": "We roast.",
        "files": files, "created_at": "2026-12-20T09:00:00Z" })
}

fn build_old() -> OldWorkspace {
    let row = json!({
        "id": uuid::Uuid::new_v4(), "time_zone": "Europe/Berlin", "people": [], "waiting": {},
        "created_at": "2026-12-01T09:00:00Z",
        "drafts": [build_draft("Beans", &["a.png", "b.png"])],
        "archive": [build_draft("Beans", &["c.png"])],
    });
    serde_json::from_value(row).expect("The old workspace did not load.")
}

fn build_files() -> SizedFiles {
    let rows = ["b.png", "c.png"].map(|key| {
        let file = WorkFile {
            key: format!("images/{key}"),
            name: "picture.png".to_string(),
        };
        (key.to_string(), (file, 4))
    });
    rows.into_iter().collect()
}

#[test]
fn list_archive_in_folder() {
    let old = build_old();
    let entries = old.list_work(&build_files());
    let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
    let [words, picture, old_words, old_picture] = names.as_slice() else {
        panic!("The list has a wrong length: {names:?}.");
    };
    assert!(!words.contains("Archive") && words.ends_with("Beans/words.txt"));
    assert!(picture.ends_with("Beans/2 picture.png"), "{picture}");
    assert!(old_words.starts_with("Archive/2026-12-20"), "{old_words}");
    assert!(old_picture.ends_with("Beans/1 picture.png"));
    assert_eq!(old.list_files().len(), 2);
    assert_eq!(old.list_all_files().len(), 3);
    assert_eq!(old.count_numbers().drafts, 1);
}

#[test]
fn write_lost_picture() {
    let entries = build_old().list_work(&build_files());
    let texts = entries.iter().filter_map(|entry| match &entry.source {
        WorkSource::Text(text) => Some(text.as_str()),
        WorkSource::Media { .. } => None,
    });
    let texts: Vec<&str> = texts.collect();
    let line = "Photo or clip 1 is missing. We did not find it in Zonehook";
    assert!(texts[0].contains(line), "{}", texts[0]);
    assert!(!texts[1].contains("missing"));
}

#[test]
fn find_old_trial() {
    let now = Utc::now();
    let build = |plan: &str, days: i64| -> OldCredits {
        let end = now + Duration::days(days);
        let row = json!({ "id": uuid::Uuid::new_v4(), "plan": plan, "starts_at": now,
            "ends_at": end, "left": 500 });
        serde_json::from_value(row).expect("The credits did not load.")
    };
    assert!(build("trial", -1).is_old_trial(now));
    assert!(!build("trial", 1).is_old_trial(now));
    assert!(!build("starter", -1).is_old_trial(now));
}
