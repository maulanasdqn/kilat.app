use super::*;
use crate::api::result_types::ResultPage;

const PAGE: &str = include_str!("../../api/samples/result_page.json");

fn read_row() -> ResultRow {
    let page: ResultPage = serde_json::from_str(PAGE).expect("The page did not load.");
    page.rows.into_iter().next().expect("The page is empty.")
}

#[test]
fn compare_with_usual() {
    let find = |count| UsualLevel::compare(count, 2_410).format_line();
    assert_eq!(find(4_820), "twice your usual");
    let level = UsualLevel::compare(4_820, 2_410);
    assert_eq!(level.format_cell(), "Twice your usual");
    assert_eq!(find(7_300), "3 times your usual");
    assert_eq!(find(6_100), "more than twice your usual");
    assert_eq!(find(8_300), "more than 3 times your usual");
    let level = UsualLevel::compare(4_820, 1_900);
    assert_eq!(level.format_title(), "More than twice your usual views");
    assert_eq!(find(3_000), "more than usual");
    assert_eq!(find(2_300), "about your usual");
    assert_eq!(find(1_700), "less than usual");
    assert_eq!(find(1_130), "half your usual");
    assert_eq!(find(200), "far less than usual");
    assert_eq!(UsualLevel::compare(0, 0), UsualLevel::Same);
    assert_eq!(UsualLevel::compare(3, 0), UsualLevel::More);
}

#[test]
fn show_views_of_row() {
    let mut row = read_row();
    let numbers = row.numbers.expect("The numbers are not there.");
    assert_eq!(
        format_views(&row, &numbers),
        "4,820 views, twice your usual"
    );
    assert_eq!(
        format_reactions(&row, &numbers),
        "312 likes. Comments and shares not known"
    );
    row.usual.views = None;
    assert_eq!(
        format_views(&row, &numbers),
        "4,820 views, too early to compare"
    );
    assert_eq!(format_place_day(&row), "Instagram, December 14");
}

#[test]
fn show_reactions_of_post() {
    let build = |likes, comments, shares| ResultNumbers {
        views: 100,
        likes,
        comments,
        shares,
    };
    let mut row = read_row();
    let find = |numbers: ResultNumbers| format_reactions(&row, &numbers);
    let full = build(Some(1), Some(0), Some(41));
    assert_eq!(find(full), "1 like, 0 comments, 41 shares");
    let none = build(None, None, None);
    assert_eq!(find(none), "Likes, comments and shares not known");
    row.is_article = true;
    let find = |numbers: ResultNumbers| format_reactions(&row, &numbers);
    assert_eq!(find(none), "Comments not known");
    let known = build(None, Some(3), None);
    assert_eq!(find(known), "3 comments");
}

#[test]
fn show_rate_in_words() {
    let mut row = read_row();
    let find = |row: &ResultRow| format_rate(row).unwrap_or_default();
    assert_eq!(find(&row), "6 of every 100 views gave a like");
    row.usual.rate = Some(5);
    row.rate = Some(0);
    row.numbers = Some(ResultNumbers {
        views: 1_000,
        likes: Some(1),
        comments: Some(0),
        shares: Some(1),
    });
    assert_eq!(
        find(&row),
        "Fewer than 1 of every 100 views gave a like, a comment or a share. Your usual is 5"
    );
    row.rate = None;
    assert_eq!(format_rate(&row), None);
}

#[test]
fn show_change_of_sum() {
    let build = |count, change| ResultSum {
        count,
        post_count: 3,
        change,
    };
    let find = |sum: ResultSum| format_sum_line(&sum);
    assert_eq!(find(build(Some(18_240), Some(4_420))), "4,420 more");
    assert_eq!(find(build(Some(212), Some(-18))), "18 fewer");
    assert_eq!(find(build(Some(96), Some(0))), "Same as before");
    assert_eq!(find(build(Some(96), None)), "From 3 posts");
}

#[test]
fn write_line_without_numbers() {
    let mut row = read_row();
    let place = row.place.get_name();
    row.is_today = true;
    assert_eq!(
        format_no_numbers(&row),
        "Posted today. First numbers tomorrow"
    );
    row.is_today = false;
    assert_eq!(
        format_no_numbers(&row),
        format!("kilat cannot read {place} yet")
    );
    for is_today in [true, false] {
        let row = ResultRow {
            is_article: true,
            is_today,
            ..row.clone()
        };
        assert_eq!(format_no_numbers(&row), "Your article is live");
    }
}
