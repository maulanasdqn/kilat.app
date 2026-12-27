use std::collections::BTreeSet;

use chrono::NaiveDate;

use super::*;

#[test]
fn build_plain_folder_name() {
    let day = NaiveDate::from_ymd_opt(2026, 12, 20).expect("The day is not valid.");
    let name = build_folder_name(day, "../Kopi: 50% \"off\"\n/ café");
    assert_eq!(name, "2026-12-20 Kopi 50 off café");
    assert_eq!(build_folder_name(day, "?!"), "2026-12-20");
    assert!(build_folder_name(day, &"a".repeat(200)).chars().count() < 80);
}

#[test]
fn build_two_names() {
    let mut used = BTreeSet::new();
    assert_eq!(build_new_name("Beans", &mut used), "Beans");
    assert_eq!(build_new_name("beans", &mut used), "beans 2");
    assert_eq!(build_new_name("Beans", &mut used), "Beans 3");
}

#[test]
fn find_day_of_folder() {
    let find = |name: &str| {
        let source = WorkSource::Text(String::new());
        let name = name.to_string();
        WorkEntry { name, source }.find_day()
    };
    let day = NaiveDate::from_ymd_opt(2026, 12, 20);
    assert_eq!(find("2026-12-20 Kopi/words.txt"), day);
    assert_eq!(find("Archive/2026-12-20 Post Kopi/video"), day);
    assert_eq!(find("read me.txt"), None);
}
