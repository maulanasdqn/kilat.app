use super::*;
use crate::domain::daily_search::WatchedBrand;

fn build_topic_in(country: &str) -> QuestionTopic {
    QuestionTopic {
        word: "coffee beans".to_string(),
        country: country.to_string(),
    }
}

fn build_topic() -> QuestionTopic {
    build_topic_in("US")
}

fn build_video(name: &str, followers: i64, comments: &[&str]) -> CommentedVideo {
    let link = format!("https://www.youtube.com/watch?v={name}");
    CommentedVideo {
        comments: comments
            .iter()
            .map(|id| VideoComment {
                link: format!("{link}&lc={id}"),
                text: format!("{id}?"),
            })
            .collect(),
        link,
        title: name.to_string(),
        channel: format!("{name} channel"),
        followers: Some(followers),
        ..CommentedVideo::default()
    }
}

fn build_draft(text: &str, comments: &[usize], videos: &[usize]) -> QuestionDraft {
    QuestionDraft {
        text: text.to_string(),
        comments: comments.to_vec(),
        videos: videos.to_vec(),
    }
}

#[test]
fn count_real_comments() {
    let videos = [
        build_video("one", 500, &["a", "b"]),
        build_video("two", 900, &["c", "d"]),
    ];
    let drafts = [
        build_draft(
            "How long do beans stay fresh?",
            &[1, 3, 4, 4, 9, 0],
            &[1, 7],
        ),
        build_draft("Can I freeze beans?", &[3, 2], &[]),
        build_draft("How long do BEANS stay fresh?", &[2], &[]),
        build_draft("Keep beans dry", &[2], &[]),
        build_draft("What is a roast date?", &[40], &[]),
    ];
    let found = build_questions(&build_topic(), (&drafts, &videos), Utc::now());
    let counts: Vec<_> = found
        .iter()
        .map(|question| (question.count_asks(), question.places.len()))
        .collect();
    assert_eq!(counts, [(3, 2), (1, 1)]);
    let links = &found[0].places[0].comments;
    assert_eq!(links[0], "https://www.youtube.com/watch?v=two&lc=c");
    assert_eq!(
        found[0].answer, None,
        "A small channel is not a large answer."
    );
}

#[test]
fn show_open_question_first() {
    let videos = [
        build_video("one", 100_000, &["a", "b", "c"]),
        build_video("two", 99_999, &["d", "e", "f"]),
    ];
    let drafts = [
        build_draft("Which grind?", &[1, 2, 3], &[2, 1]),
        build_draft("Which water?", &[4], &[2]),
        build_draft("Which cup?", &[5, 6], &[]),
    ];
    let mut found = build_questions(&build_topic(), (&drafts, &videos), Utc::now());
    sort_questions(&mut found);
    let texts: Vec<_> = found
        .iter()
        .map(|question| question.text.as_str())
        .collect();
    assert_eq!(texts, ["Which cup?", "Which water?", "Which grind?"]);
    let answer = found[2].answer.as_ref();
    assert_eq!(
        answer.map(|answer| answer.channel.as_str()),
        Some("one channel")
    );
}

#[test]
fn show_same_question_once() {
    let videos = [build_video("one", 1, &["a", "b", "c"])];
    let build = |country: &str, comments: &[usize]| {
        let topic = build_topic_in(country);
        build_questions(
            &topic,
            (&[build_draft("Which grind?", comments, &[])], &videos),
            Utc::now(),
        )
    };
    let mut found = [build("US", &[1]), build("GB", &[1, 2])].concat();
    sort_questions(&mut found);
    assert_eq!((found.len(), found[0].count_asks()), (1, 2));
}

#[test]
fn use_same_id_again() {
    let videos = [build_video("one", 1, &["a"])];
    let build = |text: &str, country: &str| {
        let topic = build_topic_in(country);
        build_questions(
            &topic,
            (&[build_draft(text, &[1], &[])], &videos),
            Utc::now(),
        )[0]
        .id
    };
    assert_eq!(build("Which grind?", "US"), build("which  GRIND?", "US"));
    assert_ne!(build("Which grind?", "US"), build("Which grind?", "DE"));
}

#[test]
fn wait_for_next_look() {
    let now = Utc::now();
    let is_due = |state: LookState, minutes: i64| {
        let look = QuestionLook {
            topic: build_topic(),
            state,
            started_at: now - Duration::minutes(minutes),
            videos: 0,
        };
        look.is_due(now)
    };
    assert!(!is_due(LookState::Running, 4) && is_due(LookState::Running, 5));
    assert!(!is_due(LookState::Waiting, 59) && is_due(LookState::Failed, 60));
    assert!(!is_due(LookState::Found, 19 * 60) && is_due(LookState::Empty, 20 * 60));
}

#[test]
fn list_topics_of_brand() {
    let brand = WatchedBrand {
        countries: vec!["US".to_string(), "DE".to_string(), "FR".to_string()],
        product_types: vec!["Coffee beans".to_string(), "Mugs".to_string()],
        ..WatchedBrand::default()
    };
    let topics = brand.list_question_topics();
    let countries: Vec<_> = topics.iter().map(|topic| topic.country.as_str()).collect();
    assert_eq!(countries, ["US", "DE", "FR", "US"]);
    assert_ne!(topics[0].word, topics[1].word);
}

#[test]
fn find_question_marks() {
    assert!(has_question("Which grind?") && has_question("\u{61f}") && has_question("\u{ff1f}"));
    assert!(!has_question("Great video"));
}
