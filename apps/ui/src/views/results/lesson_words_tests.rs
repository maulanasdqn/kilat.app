use super::*;

fn build_lesson((opening, count): (PostOpening, i64), percent: Option<i64>) -> PostLesson {
    PostLesson {
        opening,
        count,
        total: 12,
        percent,
        is_carousel: false,
        example_id: (count > 0).then(|| "p1".to_string()),
    }
}

#[test]
fn format_clear_lesson() {
    let lesson = build_lesson((PostOpening::Question, 5), Some(200));
    assert_eq!(format_lesson_title(&lesson), "Questions work best for you");
    let line = "In 90 days, 5 of 12 posts start with a question. They get twice the views";
    assert_eq!(format_lesson_line(&lesson), line);
    assert_eq!(format_lesson_action(&lesson), "Write another question");
    let gains = [150, 250, 300, 1_240].map(format_gain);
    let wanted = [
        "more views",
        "more than twice the views",
        "3 times the views",
        "12 times the views",
    ];
    assert_eq!(gains, wanted);
}

#[test]
fn format_carousel_lesson() {
    let lesson = PostLesson {
        is_carousel: true,
        ..build_lesson((PostOpening::Plain, 6), Some(305))
    };
    assert_eq!(format_lesson_title(&lesson), "Carousels work best for you");
    let line = "In 90 days, 6 of 12 posts are carousels. They get 3 times the views";
    assert_eq!(format_lesson_line(&lesson), line);
    assert_eq!(format_lesson_action(&lesson), "Make another carousel");
}

#[test]
fn format_open_lesson() {
    let format = |opening, count| format_lesson_line(&build_lesson((opening, count), None));
    let lines = [
        format(PostOpening::Question, 0),
        format(PostOpening::Number, 1),
        format(PostOpening::Question, 6),
    ];
    let wanted = [
        "In 90 days, 0 of 12 posts start with a question. Try one",
        "In 90 days, 1 of 12 posts has a number in the first line. Try one more",
        "No way to start gets clearly more views than the others",
    ];
    assert_eq!(lines, wanted);
    let lesson = build_lesson((PostOpening::Number, 0), None);
    assert_eq!(format_lesson_title(&lesson), "No clear winner yet");
    assert_eq!(format_lesson_action(&lesson), "Write a post");
}
