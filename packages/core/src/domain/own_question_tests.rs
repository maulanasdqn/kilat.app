use super::*;

fn build_topics(words: &[&str]) -> Vec<QuestionTopic> {
    let build = |word: &&str| QuestionTopic {
        word: (*word).to_string(),
        country: "NL".to_string(),
    };
    words.iter().map(build).collect()
}

fn build_word(text: &str, topics: &[QuestionTopic]) -> String {
    let country = "NL".to_string();
    let own = OwnTopic::build(text, (Some(&country), topics));
    own.expect("The question was refused.").topic.word
}

#[test]
fn build_word_with_product() {
    let mut topics = build_topics(&["Tea", "Coffee beans", "Stone mug"]);
    topics[0].country = "DE".to_string();
    assert_eq!(
        build_word("Do people want a subscription?", &topics),
        "do people want a subscription? coffee beans"
    );
    assert_eq!(
        build_word("Do mugs break?", &topics),
        "do mugs break? stone mug"
    );
    assert_eq!(
        build_word("Can coffee beans get old?", &topics),
        "can coffee beans get old?"
    );
    let long = build_word(&"why ".repeat(40), &topics);
    assert!(long.ends_with(" coffee beans"), "{long}");
}

#[test]
fn build_topic_from_text() {
    let country = "NL".to_string();
    let found = OwnTopic::build("  Do people want  DECAF? ", (Some(&country), &[])).unwrap();
    assert_eq!(found.text, "Do people want DECAF?");
    assert_eq!(found.topic.word, "do people want decaf?");
    assert_eq!(found.topic.country, "NL");
    assert!(OwnTopic::build(" ? ", (Some(&country), &[])).is_err());
    assert!(OwnTopic::build("Decaf", (None, &[])).is_err());
}
