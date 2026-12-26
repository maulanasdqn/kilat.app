use super::*;
use crate::api::question_types::QuestionPlace;
use crate::api::question_types::QuestionPost;
use crate::api::question_types::TopicLook;
use crate::api::question_types::VideoAnswer;

fn build_question(asks: i64, videos: usize) -> Question {
    let place = QuestionPlace {
        link: String::new(),
        title: String::new(),
        channel: String::new(),
        comments: Vec::new(),
    };
    Question {
        id: "one".to_string(),
        text: "Which grind?".to_string(),
        word: "coffee beans".to_string(),
        country: "US".to_string(),
        asks,
        places: vec![place; videos],
        answer: None,
        post: None,
    }
}

fn build_list(states: &[LookState]) -> QuestionList {
    let topics = states.iter().map(|state| TopicLook {
        word: "coffee beans".to_string(),
        country: "US".to_string(),
        state: *state,
        looked_at: "2020-03-02T10:00:00Z".to_string(),
    });
    QuestionList {
        topics: topics.collect(),
        is_looking: states.contains(&LookState::Running),
        total: 0,
        items: Vec::new(),
    }
}

#[test]
fn show_ask_count() {
    assert_eq!(
        build_question(41, 9).format_asks(),
        "Asked 41 times, under 9 videos"
    );
    assert_eq!(
        build_question(1, 1).format_asks(),
        "Asked one time, under 1 video"
    );
    assert_eq!(
        build_question(2, 1).format_asks(),
        "Asked two times, under 1 video"
    );
}

#[test]
fn show_large_answer() {
    let mut question = build_question(3, 2);
    let open = "No large channel answers it in these videos";
    assert_eq!(question.format_answer(), open);
    question.answer = Some(VideoAnswer {
        link: String::new(),
        channel: "Bean School".to_string(),
    });
    assert_eq!(
        question.format_answer(),
        "Bean School answers it in a video"
    );
    assert_eq!(question.format_own_answer(), None);
    question.post = Some(QuestionPost {
        id: "two".to_string(),
        created_at: "2020-12-02T10:00:00Z".to_string(),
    });
    let line = question.format_own_answer().unwrap_or_default();
    assert!(
        line.starts_with("You answered this on December 2"),
        "{line}"
    );
}

#[test]
fn show_empty_list_reason() {
    let find = |states: &[LookState], search: &str| build_list(states).format_empty(search).0;
    let found = [LookState::Found];
    assert_eq!(
        find(&found, " rye "),
        "No question fits \u{201c}rye\u{201d}"
    );
    assert_eq!(find(&[], ""), "Tell us what you sell");
    let failed = [LookState::Empty, LookState::Failed];
    assert_eq!(find(&failed, ""), "YouTube did not answer");
    let empty = [LookState::Empty, LookState::Empty];
    assert_eq!(find(&empty, ""), "No questions about coffee beans now");
}

#[test]
fn show_read_day() {
    let line = build_list(&[LookState::Found]).format_source_line();
    assert_eq!(line, "Read from public comments under YouTube videos");
    assert_eq!(build_list(&[LookState::Found]).find_old_note(), None);
    assert!(build_list(&[LookState::Waiting]).find_old_note().is_some());
}
