use serde_json::json;

use super::*;
use crate::domain::post::Post;
use crate::domain::post_result::{ResultNumbers, SavedNumbers};

const QUESTION: &str = "When were your beans roasted?";
const NUMBER: &str = "Two cups in 1 minute";
const PLAIN: &str = "Our new white mug";

fn build_result(now: DateTime<Utc>, (line, places): (&str, &[(&str, i64)])) -> Vec<PostResult> {
    let posted_at = now - Duration::days(3);
    let build_turn = |(place, _): &(&str, i64)| json!({ "place": place, "posted_at": posted_at });
    let turns: Vec<_> = places.iter().map(build_turn).collect();
    let post = json!({
        "id": Uuid::new_v4(), "product": {}, "language": "en", "state": "ready",
        "words": { "first_line": line, "text": "Ours do.", "last_line": "" },
        "started_at": posted_at, "created_at": posted_at, "posted": turns,
    });
    let post: Post = serde_json::from_value(post).expect("The post is not correct.");
    let rows = post.posted.iter().zip(places);
    let rows = rows.map(|(posted, (_, views))| PostResult {
        post: post.clone(),
        posted: posted.clone(),
        saved: Some(SavedNumbers {
            post_id: post.id,
            turn: posted.build_turn(),
            numbers: ResultNumbers {
                views: *views,
                ..ResultNumbers::default()
            },
            saved_at: now,
        }),
    });
    rows.collect()
}

fn build_results(now: DateTime<Utc>, rows: &[(&str, i64)]) -> Vec<PostResult> {
    let build = |(line, views): &(&str, i64)| build_result(now, (line, &[("instagram", *views)]));
    rows.iter().flat_map(build).collect()
}

fn build_words(first_line: &str) -> PostWords {
    PostWords {
        first_line: first_line.to_string(),
        ..PostWords::default()
    }
}

#[test]
fn find_opening_of_words() {
    let find = |line| build_words(line).find_opening();
    assert_eq!(find(QUESTION), PostOpening::Question);
    assert_eq!(find("Wo sind die 3 Tassen? Hier."), PostOpening::Question);
    assert_eq!(find(NUMBER), PostOpening::Number);
    assert_eq!(find(PLAIN), PostOpening::Plain);
    let example = build_words(QUESTION).build_example();
    let example = example.expect("The words are empty.");
    assert!(example.is_match(&build_words("How old is your bag?")));
    assert!(!example.is_match(&build_words(QUESTION)));
    assert!(!example.is_match(&build_words(PLAIN)));
    assert_eq!(PostWords::default().build_example(), None);
}

#[test]
fn find_best_opening() {
    let now = Utc::now();
    let mut rows = vec![(PLAIN, 1_000); 5];
    rows.extend([(QUESTION, 2_000); 4]);
    assert_eq!(find_lesson(&build_results(now, &rows), now), None);
    rows.push((QUESTION, 2_400));
    let results = build_results(now, &rows);
    let lesson = find_lesson(&results, now).expect("kilat has no lesson.");
    assert_eq!(
        (lesson.opening, lesson.count, lesson.total),
        (PostOpening::Question, 5, 10)
    );
    assert_eq!(lesson.percent, Some(200));
    assert_eq!(lesson.example_id, Some(results[9].post.id));
    let later = now + Duration::days(LESSON_DAYS);
    assert_eq!(find_lesson(&results, later), None);
}

#[test]
fn find_rare_opening() {
    let now = Utc::now();
    let mut rows = vec![(PLAIN, 1_000); 8];
    rows.extend([(QUESTION, 9_000), (QUESTION, 8_000)]);
    let results = build_results(now, &rows);
    let lesson = find_lesson(&results, now).expect("kilat has no lesson.");
    let shown = (lesson.opening, lesson.count, lesson.percent);
    assert_eq!(shown, (PostOpening::Number, 0, None));
    assert_eq!(lesson.example_id, None);
    rows.extend([(NUMBER, 900); 3]);
    let results = build_results(now, &rows);
    let lesson = find_lesson(&results, now).expect("kilat has no lesson.");
    assert_eq!((lesson.opening, lesson.count), (PostOpening::Question, 2));
    assert_eq!(lesson.example_id, Some(results[8].post.id));
}

#[test]
fn compare_inside_one_channel() {
    let now = Utc::now();
    let mut rows = Vec::new();
    for _ in 0..6 {
        rows.extend(build_result(now, (PLAIN, &[("tiktok", 90_000)])));
        rows.extend(build_result(now, (QUESTION, &[("instagram", 1_000)])));
    }
    let lesson = find_lesson(&rows, now).expect("kilat has no lesson.");
    assert_eq!(lesson.percent, None);
    let both = [("tiktok", 90_000), ("instagram", 1_000)];
    rows.extend(build_result(now, (PLAIN, &both)));
    let lesson = find_lesson(&rows, now).expect("kilat has no lesson.");
    assert_eq!(lesson.total, 13);
}
