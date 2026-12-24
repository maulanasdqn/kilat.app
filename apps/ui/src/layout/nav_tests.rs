use super::*;

fn find_entry(label: &str) -> NavEntry {
    list_nav_entries()
        .into_iter()
        .find(|entry| entry.label == label)
        .expect("The menu has no such entry.")
}

#[test]
fn match_explorer_on_tabs() {
    let explorer = find_entry("Explorer");
    assert!(is_entry_active(&explorer, &Route::Ads {}));
    assert!(is_entry_active(
        &explorer,
        &Route::ShopDetail { id: "s1".into() }
    ));
    assert!(!is_entry_active(&explorer, &Route::Dashboard {}));
}

#[test]
fn match_jobs_on_job() {
    assert!(is_entry_active(
        &find_entry("Jobs"),
        &Route::JobDetail { id: "j1".into() }
    ));
}

#[test]
fn find_label_names_tab() {
    assert_eq!(find_page_label(&Route::Advertisers {}), "Advertisers");
    assert_eq!(find_page_label(&Route::Brandtracker {}), "Brandtracker");
}
