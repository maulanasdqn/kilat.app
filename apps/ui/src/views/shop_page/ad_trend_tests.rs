use super::*;

fn build_figures(count: usize) -> ShopFigures {
    let week = AdWeek {
        week_start: "2026-12-21".to_string(),
        live_count: 3,
        started_count: 1,
    };
    ShopFigures {
        ad_weeks: vec![week; count],
        ads_since: Some("2026-10-08T08:00:00Z".to_string()),
        ..ShopFigures::default()
    }
}

#[test]
fn build_line_two_weeks() {
    let build = |count| build_ad_line(&build_figures(count).ad_weeks, |week| week.live_count);
    assert!(build(1).is_none());
    assert!(build(2).is_some());
}

#[test]
fn show_since_short_line() {
    let since = format_since(&build_figures(3)).unwrap();
    assert!(since.starts_with("kilat first saw an ad of this shop on"));
    assert_eq!(format_since(&build_figures(ALL_WEEKS)), None);
    assert_eq!(format_week_label(3), "New in 3 weeks");
}

#[test]
fn format_empty_chart() {
    let weeks = build_figures(6).ad_weeks;
    assert_eq!(
        format_empty(None, &weeks),
        "No new ad started in these 6 weeks"
    );
    assert_eq!(
        format_empty(None, &[]),
        "kilat found no ad of this shop in the last 12 weeks"
    );
}

#[test]
fn show_number_when_known() {
    let count = |figures: &ShopFigures| figures.ad_weeks.len() as i64;
    assert_eq!(format_known(None, count), "-");
    assert_eq!(format_known(Some(&build_figures(3)), count), "3");
}
