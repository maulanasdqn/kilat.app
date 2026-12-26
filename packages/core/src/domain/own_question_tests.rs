use super::*;

#[test]
fn build_topic_from_text() {
    let country = "NL".to_string();
    let found = OwnTopic::build("  Do people want  DECAF? ", Some(&country)).unwrap();
    assert_eq!(found.text, "Do people want DECAF?");
    assert_eq!(found.topic.word, "do people want decaf?");
    assert_eq!(found.topic.country, "NL");
    assert!(OwnTopic::build(" ? ", Some(&country)).is_err());
    assert!(OwnTopic::build("Decaf", None).is_err());
}
