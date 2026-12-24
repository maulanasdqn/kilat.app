use super::*;

fn build_search(state: SearchState, minutes: i64) -> BrandSearch {
    BrandSearch {
        state,
        started_at: Utc::now() - Duration::minutes(minutes),
    }
}

#[test]
fn open_search_after_pause() {
    let now = Utc::now();
    assert!(!build_search(SearchState::Running, 1).is_open(now));
    assert!(build_search(SearchState::Running, 4).is_open(now));
    assert!(!build_search(SearchState::Failed, 4).is_open(now));
    assert!(build_search(SearchState::Failed, 31).is_open(now));
    assert!(!build_search(SearchState::Found, 60).is_open(now));
    assert!(build_search(SearchState::Found, 60 * 25).is_open(now));
}

#[test]
fn stop_search_that_hangs() {
    let now = Utc::now();
    assert!(build_search(SearchState::Running, 1).is_running(now));
    assert!(!build_search(SearchState::Running, 4).is_running(now));
    assert!(!build_search(SearchState::Found, 1).is_running(now));
}

#[test]
fn build_topic_needs_country() {
    let mut profile = BrandProfile::default();
    profile.details.product_types = vec!["Coffee beans".into(), "Tea".into()];
    assert_eq!(SearchTopic::build(&profile), None);
    profile.countries = vec!["US".into()];
    let topic = SearchTopic::build(&profile).expect("The brand has a type and a country.");
    assert_eq!(
        (topic.product_type.as_str(), topic.country.as_str()),
        ("Coffee beans", "US")
    );
}
