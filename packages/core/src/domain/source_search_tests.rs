use super::*;

fn build_search(state: SearchState, minutes: i64) -> SourceSearch {
    SourceSearch {
        topic: SearchTopic::build(META_SOURCE, "Coffee beans", Some("us")),
        state,
        priority: PERSON_PRIORITY,
        row_count: 0,
        started_at: Utc::now() - Duration::minutes(minutes),
        shop_id: None,
        next_try_at: None,
        looked_at: None,
        tried_at: None,
    }
}

#[test]
fn join_search_that_runs() {
    let now = Utc::now();
    let running = build_search(SearchState::Running, 1);
    assert!(running.is_running(now) && !running.is_open(now, PERSON_PRIORITY));
    let lost = build_search(SearchState::Running, 11);
    assert!(!lost.is_running(now) && lost.is_open(now, PERSON_PRIORITY));
    let daily = SourceSearch {
        priority: DAILY_PRIORITY,
        ..running
    };
    assert!(daily.is_open(now, PERSON_PRIORITY));
    assert!(!daily.is_open(now, DAILY_PRIORITY));
}

#[test]
fn use_fresh_ads() {
    let now = Utc::now();
    for state in [SearchState::Found, SearchState::Empty, SearchState::Failed] {
        assert!(!build_search(state, 60).is_open(now, PERSON_PRIORITY));
        assert!(build_search(state, 60 * 25).is_open(now, PERSON_PRIORITY));
        assert!(build_search(state, 60).is_open(now, DAILY_PRIORITY));
    }
}

#[test]
fn wait_for_next_try() {
    let now = Utc::now();
    let mut waiting = build_search(SearchState::Waiting, 30);
    waiting.next_try_at = Some(now + Duration::minutes(5));
    assert!(!waiting.is_open(now, PERSON_PRIORITY));
    waiting.next_try_at = Some(now - Duration::minutes(11));
    assert!(waiting.is_open(now, PERSON_PRIORITY));
}

#[test]
fn build_next_try() {
    let now = Utc::now();
    let pause = build_search(SearchState::Running, 1).topic.find_pause();
    let first = SearchOutcome::build_failed(Some(pause), now);
    assert_eq!(first.state, SearchState::Waiting);
    assert_eq!(first.next_try_at, Some(now + Duration::minutes(10)));
    let last = SearchOutcome::build_failed(None, now);
    assert_eq!((last.state, last.next_try_at), (SearchState::Failed, None));
    assert!(build_search(SearchState::Failed, 1).has_next_day());
}

#[test]
fn start_shop_again() {
    let now = Utc::now();
    let shop = SearchTopic::build("shopify", "fixed-brew.example", None);
    assert_eq!(shop.find_pause(), Duration::minutes(5));
    for state in [SearchState::Failed, SearchState::Waiting] {
        assert!(build_search(state, 2).can_start_again(now));
        assert!(!build_search(state, 0).can_start_again(now));
    }
    for state in [SearchState::Running, SearchState::Empty] {
        assert!(!build_search(state, 2).can_start_again(now));
    }
}

#[test]
fn find_new_try() {
    let mut search = build_search(SearchState::Running, 1);
    assert!(!search.is_new_try());
    search.tried_at = Some(search.started_at);
    assert!(!search.is_new_try());
    search.tried_at = Some(search.started_at - Duration::minutes(5));
    assert!(search.is_new_try());
}

#[test]
fn find_earlier_read() {
    let mut search = build_search(SearchState::Running, 1);
    search.tried_at = Some(search.started_at - Duration::nanoseconds(40));
    assert!(!search.has_earlier_read());
    search.tried_at = Some(search.started_at - Duration::hours(36));
    assert!(search.has_earlier_read());
    search.tried_at = None;
    search.looked_at = Some(search.started_at - Duration::hours(36));
    assert!(search.has_earlier_read());
}
