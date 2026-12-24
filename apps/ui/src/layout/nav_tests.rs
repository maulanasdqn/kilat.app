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
    assert!(is_entry_active(
        &explorer,
        &Route::Ads {
            list: ListQuery::default()
        }
    ));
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
fn filters_keep_the_entry_active() {
    let list = ListQuery::from("q=glow");
    let entry = find_entry("Brandtracker");
    assert!(is_entry_active(&entry, &Route::Brandtracker { list }));
}

#[test]
fn page_label_names_the_tab() {
    assert_eq!(
        find_page_label(&Route::Advertisers {
            list: ListQuery::default()
        }),
        "Advertisers"
    );
    assert_eq!(
        find_page_label(&Route::Brandtracker {
            list: ListQuery::default()
        }),
        "Brandtracker"
    );
}
