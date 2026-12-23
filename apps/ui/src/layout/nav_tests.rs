use super::*;

fn find_entry(label: &str) -> NavEntry {
    list_nav_entries()
        .into_iter()
        .find(|entry| entry.label == label)
        .expect("The menu has no such entry.")
}

#[test]
fn explorer_is_active_on_each_tab() {
    let explorer = find_entry("Explorer");
    assert!(is_entry_active(&explorer, &Route::Ads {}));
    assert!(is_entry_active(
        &explorer,
        &Route::ShopDetail { id: "s1".into() }
    ));
    assert!(!is_entry_active(&explorer, &Route::Dashboard {}));
}

#[test]
fn jobs_is_active_on_a_job() {
    assert!(is_entry_active(
        &find_entry("Jobs"),
        &Route::JobDetail { id: "j1".into() }
    ));
}

#[test]
fn page_label_names_the_tab() {
    assert_eq!(find_page_label(&Route::Advertisers {}), "Advertisers");
    assert_eq!(find_page_label(&Route::Brandtracker {}), "Brandtracker");
}
