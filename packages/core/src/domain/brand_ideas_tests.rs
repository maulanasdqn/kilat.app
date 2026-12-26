use super::*;
use crate::domain::post::PostProduct;
use crate::domain::product_ideas::tests::{build_service, build_world, write_ideas};

fn list_keys(ideas: &[WeekIdea]) -> Vec<&str> {
    ideas.iter().map(|idea| idea.key.as_str()).collect()
}

#[test]
fn use_each_brand_angle() {
    let mut sources = build_service();
    let now = Utc::now();
    let ideas = sources.list_ideas(now);
    let wanted = [
        "subject",
        "subject:use",
        "subject:question",
        "subject:detail",
    ];
    assert_eq!(list_keys(&ideas), wanted);
    assert!(ideas.iter().all(|idea| idea.product_id.is_none()));
    write_ideas(&mut sources, (&ideas, now));
    sources.hidden = vec!["subject:person".to_string()];
    let ideas = sources.list_ideas(now);
    assert_eq!(list_keys(&ideas), ["subject:moment", "subject:start"]);
    sources.subject = None;
    assert_eq!(sources.list_ideas(now), Vec::new());
}

#[test]
fn list_mixed_kinds() {
    let sources = build_world(2, &["Is it safe?", "Is it free?"]);
    let ideas = sources.list_ideas(Utc::now());
    let kinds = ideas.iter().filter_map(|idea| idea.key.split(':').next());
    let kinds: Vec<&str> = kinds.collect();
    assert_eq!(kinds, ["ad", "subject", "question", "ad"]);
}

#[test]
fn hide_answered_question() {
    let mut sources = build_world(0, &["Is it safe?"]);
    sources.subject = Some(PostProduct {
        title: "A budget app".to_string(),
        ..PostProduct::default()
    });
    let ideas = sources.list_ideas(Utc::now());
    let text = "Is it safe?".to_string();
    assert_eq!(ideas[1].reason, IdeaReason::Question { text });
    write_ideas(&mut sources, (&ideas[1..2], Utc::now()));
    let left = sources.list_ideas(Utc::now());
    assert!(left.iter().all(|idea| idea.question_id.is_none()));
}

#[test]
fn use_short_brand_name() {
    let read_line = |sources: &IdeaSources| match &sources.list_ideas(Utc::now())[0].reason {
        IdeaReason::Subject { line, .. } => line.clone(),
        reason => panic!("This is a different idea: {reason:?}"),
    };
    let mut sources = build_service();
    assert_eq!(read_line(&sources), "A private budget app");
    sources.brand_name = "Tally Jar".to_string();
    assert_eq!(read_line(&sources), "Tally Jar");
}
