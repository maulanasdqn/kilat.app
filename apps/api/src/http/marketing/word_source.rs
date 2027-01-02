use kilat_core::domain::source_search::SearchState;

use super::SourceView;

const fn get_state_place(state: SearchState) -> usize {
    match state {
        SearchState::Running => 0,
        SearchState::Waiting => 1,
        SearchState::Failed => 2,
        SearchState::Found => 3,
        SearchState::Empty => 4,
        SearchState::Closed => 5,
    }
}

fn merge_source(first: SourceView, other: &SourceView) -> SourceView {
    let times = [first.next_try_at, other.next_try_at];
    let is_first = get_state_place(first.state) <= get_state_place(other.state);
    SourceView {
        state: if is_first { first.state } else { other.state },
        next_try_at: times.into_iter().flatten().min(),
        has_next_day: first.has_next_day || other.has_next_day,
        source: first.source,
        ad_count: first.ad_count.max(other.ad_count),
    }
}

pub fn merge_sources(views: Vec<SourceView>) -> Vec<SourceView> {
    let mut merged: Vec<SourceView> = Vec::new();
    for view in views {
        let place = merged.iter().position(|row| row.source == view.source);
        if let Some(place) = place {
            let first = merged.remove(place);
            merged.insert(place, merge_source(first, &view));
        } else {
            merged.push(view);
        }
    }
    merged
}

#[cfg(test)]
#[path = "word_source_tests.rs"]
mod tests;
