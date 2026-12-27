use super::*;
use crate::views::projects::BoardFilter;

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

#[test]
fn hide_create_without_writer() {
    let labels = |can_write| {
        let entries = list_main_entries(can_write);
        entries.iter().map(|entry| entry.label).collect::<Vec<_>>()
    };
    assert_eq!(labels(false), ["Home", "Discover", "Projects"]);
    assert_eq!(
        labels(true),
        ["Home", "Discover", "Create", "Publish", "Results", "Projects"]
    );
    let post = Route::PostPage { id: "p1".into() };
    assert!(is_entry_active(&find_entry("Create"), &post));
    let plan = Route::Planned { id: "p1".into() };
    assert!(is_entry_active(&find_entry("Publish"), &plan));
    let (id, turn) = ("p1".to_string(), "x-1".to_string());
    let one = Route::OneResult { id, turn };
    assert!(is_entry_active(&find_entry("Results"), &one));
}

#[test]
fn find_label_of_pages() {
    let pages = [
        Route::WeekIdeas {},
        Route::WeekWriting {},
        Route::Weekly {},
        Route::Devices {},
        Route::Reminders {
            post: String::new(),
        },
    ];
    for page in pages {
        assert_ne!(find_page_label(&page), "kilat", "{page}");
    }
}

#[test]
fn hide_projects_on_phone() {
    let find_labels = |entries: Vec<NavEntry>| {
        let labels = entries.into_iter().map(|entry| entry.label);
        labels.collect::<Vec<_>>()
    };
    assert!(find_labels(list_main_entries(true)).contains(&"Projects"));
    assert!(!find_labels(list_bottom_entries(true)).contains(&"Projects"));
    let project = Route::Project {
        id: "p".into(),
        filter: BoardFilter::default(),
    };
    assert!(is_entry_active(&find_entry("Projects"), &project));
}
