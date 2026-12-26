use super::*;
use crate::api::question_types::QuestionPlace;
use crate::api::question_types::QuestionPost;
use crate::api::question_types::TopicLook;
use crate::api::question_types::VideoAnswer;
use crate::views::questions::look_row::LookRow;

fn build_question(asks: i64, videos: usize) -> Question {
    let place = QuestionPlace {
        link: String::new(),
        title: String::new(),
        quote: None,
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
        videos: 12,
        questions: 0,
    });
    QuestionList {
        topics: topics.collect(),
        is_looking: states.contains(&LookState::Running),
        last_seen_at: None,
        wider: Vec::new(),
        own: Vec::new(),
        look_credits: None,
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
    let find = |states: &[LookState], search: &str| build_list(states).format_empty(search);
    let (title, detail) = find(&[LookState::Found], " rye ");
    assert_eq!(title, "Nobody asks about \u{201c}rye\u{201d} yet");
    assert_eq!(
        detail,
        "We read 12 videos. Try other words, or look at the ads"
    );
    assert_eq!(find(&[], "").0, "Tell us what you sell");
    let failed = [LookState::Empty, LookState::Failed];
    assert_eq!(find(&failed, "").0, "YouTube did not answer");
    let waiting = [LookState::Empty, LookState::Waiting];
    assert_eq!(find(&waiting, "").0, "We read enough for today");
    let empty = [LookState::Empty, LookState::Empty];
    assert_eq!(find(&empty, "").0, "Nobody asks about coffee beans yet");
}

#[test]
fn show_look_rows() {
    let mut list = build_list(&[LookState::Running, LookState::Found, LookState::Failed]);
    list.topics[1].word = "Cold brew".to_string();
    list.topics[1].questions = 4;
    assert!(list.is_first_look());
    let rows = list.list_look_rows();
    let states: Vec<String> = rows.iter().map(LookRow::format_state).collect();
    assert_eq!(states, ["we read it now", "4 questions"]);
    assert_eq!(rows[1].format_line(), "Cold brew, 4 questions");
    let line = LookRow::build_running("Is it good?").format_line();
    assert_eq!(line, "Is it good? (we read it now)");
    list.topics[0].state = LookState::Empty;
    assert!(!list.is_first_look());
    let state = list.list_look_rows()[0].format_state();
    assert_eq!(state, "YouTube did not answer");
}

#[test]
fn show_shorter_words() {
    let mut list = build_list(&[LookState::Found]);
    list.wider = vec![crate::api::question_types::WiderWord {
        word: "decaf".to_string(),
        questions: 6,
    }];
    let detail = list.format_empty("decaf 340").1;
    assert_eq!(detail, "We read 12 videos. Shorter words find more");
    assert_eq!(
        format_waiting_questions(1),
        "1 question from a buyer waits for you"
    );
}

#[test]
fn show_read_day() {
    let line = build_list(&[LookState::Found]).format_source_line();
    assert_eq!(line, "Read from public comments under YouTube videos");
    assert_eq!(build_list(&[LookState::Found]).find_old_note(), None);
    assert!(build_list(&[LookState::Waiting]).find_old_note().is_some());
}
