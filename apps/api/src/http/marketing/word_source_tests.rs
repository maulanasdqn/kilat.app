use super::*;

fn build_view(source: &str, state: SearchState, ad_count: i64) -> SourceView {
    SourceView {
        source: source.to_string(),
        state,
        ad_count,
        next_try_at: None,
        has_next_day: state == SearchState::Failed,
    }
}

#[test]
fn merge_one_source() {
    let views = merge_sources(vec![
        build_view("meta_ads", SearchState::Found, 4),
        build_view("google_ads", SearchState::Empty, 0),
        build_view("meta_ads", SearchState::Running, 4),
        build_view("google_ads", SearchState::Failed, 0),
    ]);
    let rows: Vec<_> = views
        .iter()
        .map(|view| (view.state, view.ad_count))
        .collect();
    assert_eq!(rows, [(SearchState::Running, 4), (SearchState::Failed, 0)]);
    assert!(!views[0].has_next_day && views[1].has_next_day);
}
