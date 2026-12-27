use super::*;
use crate::domain::post_failure::{CHANGE_FAILED, WRITE_FAILED};

impl Post {
    pub fn build_test() -> Self {
        Self {
            id: Uuid::nil(),
            ad_id: None,
            idea: None,
            theme: None,
            question_id: None,
            angle: None,
            opening: None,
            like_id: None,
            product: PostProduct::default(),
            language: "English".to_string(),
            state: PostState::Ready,
            problem: None,
            words: PostWords::default(),
            place_words: Vec::new(),
            claims: Vec::new(),
            kept_words: Vec::new(),
            before: None,
            proofs: Vec::new(),
            change_count: 0,
            started_at: Utc::now() - Duration::minutes(WRITE_MINUTES + 1),
            used_at: None,
            plan: None,
            delivery: None,
            posted: Vec::new(),
            video: VideoWords::default(),
            moved: None,
            copy_of: None,
            carousel: None,
            article: None,
            stock_stop: None,
            created_at: Utc::now(),
        }
    }
}

fn build_post(state: PostState, first_line: &str) -> Post {
    let words = PostWords {
        first_line: first_line.to_string(),
        ..PostWords::default()
    };
    Post {
        state,
        words,
        ..Post::build_test()
    }
}

#[test]
fn stop_late_post() {
    let late = build_post(PostState::Writing, "").build_current(Utc::now());
    assert_eq!(late.state, PostState::Failed);
    assert_eq!(late.problem.as_deref(), Some(WRITE_FAILED));
    let changed = build_post(PostState::Writing, "Fresh").build_current(Utc::now());
    assert_eq!(changed.state, PostState::Ready);
    assert_eq!(changed.problem.as_deref(), Some(CHANGE_FAILED));
    let ready = build_post(PostState::Ready, "Fresh");
    assert_eq!(ready.clone().build_current(Utc::now()), ready);
}

#[test]
fn format_words_of_person() {
    let words = PostWords {
        first_line: "  Fresh   beans ".to_string(),
        text: "One line.\n\n\n Two  lines. \n".to_string(),
        last_line: String::new(),
    };
    let words = words.build_clean().expect("The words are not valid.");
    assert_eq!(words.first_line, "Fresh beans");
    assert_eq!(words.text, "One line.\n\nTwo lines.");
    assert!(PostWords::default().build_clean().is_err());
}
