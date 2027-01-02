use super::*;
use crate::api::brand_types::Country;

fn build_source(source: &str, state: SearchState, ad_count: i64) -> SourceLook {
    SourceLook {
        source: source.to_string(),
        state,
        ad_count,
        next_try_at: None,
        has_next_day: state == SearchState::Failed,
    }
}

fn build_look(sources: Vec<SourceLook>) -> WordLook {
    WordLook {
        word: "coffee grinder".to_string(),
        countries: vec![Country {
            code: "US".to_string(),
            name: "United States".to_string(),
        }],
        ad_count: sources.iter().map(|look| look.ad_count).sum(),
        sources,
        wider: Vec::new(),
    }
}

#[test]
fn show_look_that_runs() {
    let look = build_look(vec![
        build_source("meta_ads", SearchState::Found, 28),
        build_source("google_ads", SearchState::Running, 0),
    ]);
    assert_eq!(look.format_title(), "Looking for coffee grinder ads");
    assert_eq!(look.find_pause(), Some(LOOK_MILLIS));
    let states: Vec<String> = look
        .sources
        .iter()
        .map(|row| format_source_state(row, None))
        .collect();
    assert_eq!(states, ["28 ads", "Looking"]);
}

#[test]
fn show_look_without_ads() {
    let look = build_look(vec![
        build_source("meta_ads", SearchState::Empty, 0),
        build_source("google_ads", SearchState::Empty, 0),
    ]);
    assert!(look.is_empty() && look.find_pause().is_none());
    assert_eq!(look.format_title(), "No ads for coffee grinder");
    assert_eq!(
        look.format_detail(),
        "We looked on Facebook, Instagram and Google in the United States today"
    );
    assert_eq!(look.format_short_state(), "No ads");
}

#[test]
fn show_source_that_waits() {
    let look = build_look(vec![build_source("google_ads", SearchState::Waiting, 0)]);
    assert_eq!(look.format_title(), "Google did not open");
    assert_eq!(
        format_source_state(&look.sources[0], Some("9:20 AM")),
        "Again at 9:20 AM"
    );
    let look = build_look(vec![build_source("google_ads", SearchState::Failed, 0)]);
    assert_eq!(look.format_title(), "Google did not open today");
    assert!(look.format_detail().starts_with("We look again tomorrow"));
    assert_eq!(look.format_short_state(), "Did not open");
}

#[test]
fn show_count_after_look() {
    let look = build_look(vec![build_source("meta_ads", SearchState::Found, 1)]);
    assert_eq!(look.format_title(), "1 ad for coffee grinder");
    assert_eq!(
        look.format_detail(),
        "We looked on Facebook and Instagram in the United States today"
    );
    assert_eq!(format_first_letter("hand grinder"), "Hand grinder");
}

#[test]
fn show_look_in_countries() {
    let mut look = build_look(vec![build_source("meta_ads", SearchState::Empty, 0)]);
    look.countries.push(Country {
        code: "DE".to_string(),
        name: "Germany".to_string(),
    });
    assert_eq!(look.join_codes(), "US,DE");
    assert_eq!(
        look.format_detail(),
        "We looked on Facebook and Instagram in the United States and Germany today"
    );
}

#[test]
fn show_closed_source() {
    let mut look = build_look(vec![build_source("meta_ads", SearchState::Closed, 0)]);
    assert_eq!(look.format_title(), "No new ads for coffee grinder now");
    let detail = "We cannot look on Facebook and Instagram now. Look again later";
    assert_eq!(look.format_detail(), detail);
    assert_eq!(look.format_short_state(), "Not now");
    assert_eq!(format_source_state(&look.sources[0], None), "Not now");
    assert!(!look.is_empty());
    assert_eq!(look.find_pause(), None);
    look.ad_count = 28;
    assert_eq!(look.format_title(), "28 ads for coffee grinder");
    let detail = "We cannot look on Facebook and Instagram now. You see the ads that kilat has";
    assert_eq!(look.format_detail(), detail);
}
