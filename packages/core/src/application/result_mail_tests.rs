use uuid::Uuid;

use super::super::post_mail::tests::build_letter;
use super::*;
use crate::domain::post_place::PostPlace;

fn build_result(views: i64, percent: Option<i64>) -> WeekResult {
    WeekResult {
        key: "result:1".to_string(),
        name: "“When were your beans roasted?”".to_string(),
        place: PostPlace::Instagram,
        image_key: Some(format!("images/{}", "a".repeat(64))),
        numbers: ResultNumbers {
            views,
            comments: Some(41),
            ..ResultNumbers::default()
        },
        percent,
        lesson: Some(PostLesson {
            opening: PostOpening::Question,
            is_carousel: false,
            count: 5,
            total: 12,
            percent: Some(200),
            example_id: None,
        }),
    }
}

fn build_mail(result: &WeekResult, next: Option<&NextWork>) -> Mail {
    let letter = build_letter("Northbeam Coffee");
    letter.build_result_mail((Uuid::from_u128(1), result), next, (&[], Vec::new()))
}

#[test]
fn write_next_post() {
    let next = NextWork {
        title: "Answer “Do beans go stale in a closed bag?”".to_string(),
        path: "/create/question/2".to_string(),
    };
    let mail = build_mail(&build_result(4_820, Some(204)), Some(&next));
    let name = "“When were your beans roasted?”";
    let subject = format!("Northbeam Coffee: {name} got twice your usual views");
    assert_eq!(mail.subject, subject);
    let id = Uuid::from_u128(1);
    let link = format!("https://kilat.test/open/{id}?to=/create/question/2");
    let detail = format!(
        "{name} went out on Instagram. In 90 days, 5 of your 12 posts start with a question. \
         They get twice the views of the others"
    );
    for part in ["4,820 views, and 41 comments", &detail, &next.title, &link] {
        assert!(mail.text.contains(part), "{part} {}", mail.text);
    }
    let html = mail.html.unwrap_or_default();
    for part in ["Your next post", "Make this post", "?size=", RESULT_END] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn write_plain_result() {
    let mut result = build_result(1, None);
    result.numbers.comments = None;
    result.lesson = None;
    let mail = build_mail(&result, None);
    assert!(mail.subject.ends_with(" got 1 view"), "{}", mail.subject);
    assert!(!mail.text.contains(NEXT_LABEL));
}

#[test]
fn format_level_of_views() {
    let format = |percent| format_subject(&build_result(1_234_567, Some(percent)));
    let wanted = [
        (90, "got 1,234,567 views"),
        (130, "got more views than usual"),
        (250, "got more than twice your usual views"),
        (1_210, "got 12 times your usual views"),
    ];
    for (percent, end) in wanted {
        assert!(format(percent).ends_with(end), "{}", format(percent));
    }
}
