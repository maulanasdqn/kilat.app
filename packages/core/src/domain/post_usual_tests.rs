use serde_json::json;
use uuid::Uuid;

use super::*;
use crate::domain::post::Post;
use crate::domain::post_result::SavedNumbers;

type Row = (&'static str, i64, Option<ResultNumbers>);

fn build_numbers(views: i64, likes: Option<i64>) -> ResultNumbers {
    ResultNumbers {
        views,
        likes,
        comments: None,
        shares: None,
    }
}

fn build_results(now: DateTime<Utc>, rows: Vec<Row>) -> Vec<PostResult> {
    let build = |(place, days, numbers): Row| {
        let posted_at = now - Duration::days(days);
        let post = json!({
            "id": Uuid::new_v4(), "product": {}, "language": "en", "state": "ready",
            "started_at": posted_at, "created_at": posted_at,
            "posted": [{ "place": place, "posted_at": posted_at }],
        });
        let post: Post = serde_json::from_value(post).expect("The post is not correct.");
        let posted = post.posted[0].clone();
        let saved = numbers.map(|numbers| SavedNumbers {
            post_id: post.id,
            turn: posted.build_turn(),
            numbers,
            saved_at: now,
        });
        PostResult {
            post,
            posted,
            saved,
        }
    };
    rows.into_iter().map(build).collect()
}

#[test]
fn compare_with_other_posts() {
    let mut rows = vec![
        ("instagram", 1, Some(build_numbers(4_820, Some(312)))),
        ("instagram", 2, Some(build_numbers(2_400, Some(90)))),
        ("instagram", 3, Some(build_numbers(2_420, None))),
        ("instagram", 4, Some(build_numbers(10, Some(1)))),
        ("instagram", 5, None),
        ("tiktok", 5, Some(build_numbers(90_000, None))),
    ];
    let results = build_results(Utc::now(), rows.clone());
    assert_eq!(find_usual(&results, &results[0]), UsualNumbers::default());
    rows.push(("instagram", 6, Some(build_numbers(9_000, None))));
    let results = build_results(Utc::now(), rows);
    let usual = find_usual(&results, &results[0]);
    assert_eq!((usual.views, usual.likes), (Some(2_410), None));
    assert_eq!(find_usual(&results, &results[5]).views, None);
}

#[test]
fn count_rate_of_known() {
    let build = |views, likes, comments, shares| ResultNumbers {
        views,
        likes,
        comments,
        shares,
    };
    let full = build(4_820, Some(312), Some(28), Some(41));
    assert_eq!(full.find_rate(), Some(8));
    assert_eq!(build(1_000, Some(2), None, None).find_rate(), Some(0));
    assert_eq!(build(1_000, None, None, None).find_rate(), None);
    assert_eq!(build(0, Some(2), None, None).find_rate(), None);
    assert_eq!(build(10, Some(40), None, None).find_rate(), None);
}

#[test]
fn compare_two_periods() {
    let now = Utc::now();
    let rows = vec![
        ("x", 1, Some(build_numbers(100, Some(5)))),
        ("x", 6, Some(build_numbers(50, None))),
        ("x", 6, None),
        ("x", 8, Some(build_numbers(170, None))),
        ("x", 20, Some(build_numbers(900, Some(9)))),
    ];
    let results = build_results(now, rows);
    let sums = build_sums(&results, (7, now));
    let views = ResultSum {
        count: Some(150),
        post_count: 2,
        change: Some(-20),
    };
    assert_eq!(sums.views, views);
    assert_eq!((sums.likes.count, sums.likes.change), (Some(5), None));
    assert_eq!(sums.shares, ResultSum::default());
    assert_eq!(
        build_sums(&results, (30, now)).views.change,
        None,
        "The period before has no post."
    );
}
