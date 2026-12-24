use super::*;

fn find_entry(label: &str) -> NavEntry {
    list_nav_entries()
        .into_iter()
        .find(|entry| entry.label == label)
        .expect("The menu has no such entry.")
}

#[test]
fn match_discover_on_tabs() {
    let discover = find_entry("Discover");
    assert!(is_entry_active(
        &discover,
        &Route::Ads {
            list: ListQuery::default()
        }
    ));
    assert!(is_entry_active(
        &discover,
        &Route::ShopDetail { id: "s1".into() }
    ));
    let (word, country) = ("mug".to_string(), "US".to_string());
    assert!(is_entry_active(
        &discover,
        &Route::Looking { word, country }
    ));
    assert!(!is_entry_active(&discover, &Route::Dashboard {}));
}

#[test]
fn match_jobs_on_job() {
    assert!(is_entry_active(
        &find_entry("Jobs"),
        &Route::JobDetail { id: "j1".into() }
    ));
}

#[test]
fn match_entry_with_filters() {
    let list = ListQuery::from("q=glow");
    let entry = find_entry("Discover");
    assert!(is_entry_active(&entry, &Route::Brands { list }));
}

#[test]
fn find_label_names_tab() {
    assert_eq!(
        find_page_label(&Route::Brands {
            list: ListQuery::default()
        }),
        "Brands"
    );
}
