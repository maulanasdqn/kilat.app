use chrono::{Duration, Utc};
use kilat_core::adapter::surreal::{
    SurrealConfig, SurrealPostRepository, SurrealQuestionRepository, SurrealStore,
};
use kilat_core::domain::buyer_question::{BuyerQuestion, LookState, QuestionTopic, VideoAnswer};
use kilat_core::domain::post_port::{PostDraft, PostRepository};
use kilat_core::domain::product_angle::ProductAngle;
use kilat_core::domain::question_place::QuestionPlace;
use kilat_core::domain::question_port::{LookEnd, QuestionRepository};
use uuid::Uuid;

async fn connect_store() -> Option<SurrealStore> {
    let url = std::env::var("KILAT_TEST_SURREAL_URL").ok()?;
    let config = SurrealConfig {
        url,
        namespace: "kilat_test".to_string(),
        database: format!("run_{}", Uuid::new_v4().simple()),
        username: "root".to_string(),
        password: std::env::var("KILAT_TEST_SURREAL_PASS").unwrap_or_default(),
    };
    let store = SurrealStore::connect(&config).await;
    Some(store.expect("SurrealDB did not connect."))
}

fn build_topic(country: &str) -> QuestionTopic {
    QuestionTopic {
        word: "coffee beans".to_string(),
        country: country.to_string(),
    }
}

fn build_question(country: &str, text: &str) -> BuyerQuestion {
    BuyerQuestion {
        id: Uuid::new_v4(),
        topic: build_topic(country),
        text: text.to_string(),
        places: vec![QuestionPlace {
            link: "https://example.com/one".to_string(),
            title: "One".to_string(),
            channel: "Beans".to_string(),
            quote: Some("Which one?".to_string()),
            comments: vec!["https://example.com/one&lc=a".to_string()],
        }],
        answer: Some(VideoAnswer {
            link: "https://example.com/two".to_string(),
            channel: "Large".to_string(),
        }),
        seen_at: Utc::now(),
    }
}

#[tokio::test]
async fn start_one_look() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let questions = SurrealQuestionRepository::new(store);
    let (topic, now) = (build_topic("US"), Utc::now());
    let (first, second) = tokio::join!(
        questions.try_start_look(&topic, now),
        questions.try_start_look(&topic, now)
    );
    assert!(first? != second?, "Two people started the same look.");
    let end = LookEnd {
        state: LookState::Found,
        videos: 9,
    };
    questions.save_look(&topic, end).await?;
    let topics = [topic.clone(), build_topic("DE")];
    let looks = questions.list_looks(&topics).await?;
    assert_eq!((looks.len(), looks[0].state), (1, LookState::Found));
    assert_eq!(looks[0].videos, 9);
    assert!(
        !questions
            .try_start_look(&topic, now + Duration::hours(19))
            .await?
    );
    assert!(
        questions
            .try_start_look(&topic, now + Duration::hours(20))
            .await?
    );
    Ok(())
}

#[tokio::test]
async fn save_questions_of_topic() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let questions = SurrealQuestionRepository::new(store);
    let mut first = build_question("US", "Which grind?");
    let other = build_question("DE", "Welche Mühle?");
    questions.save_questions(&[first.clone(), other]).await?;
    first.answer = None;
    questions.save_questions(&[first.clone()]).await?;
    let found = questions.list_questions(&[build_topic("US")]).await?;
    assert_eq!(found.len(), 1);
    assert_eq!((&found[0].places, &found[0].answer), (&first.places, &None));
    let one = questions.find_question(first.id).await?;
    assert_eq!(one.map(|question| question.text), Some(first.text.clone()));
    questions.delete_questions(&[first.id]).await?;
    assert!(questions.find_question(first.id).await?.is_none());
    questions.save_questions(&[first.clone()]).await?;
    questions.delete_old_questions(Utc::now()).await?;
    assert!(questions.find_question(first.id).await?.is_none());
    Ok(())
}

#[tokio::test]
async fn save_visit_of_brand() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let questions = SurrealQuestionRepository::new(store);
    let (first, other) = (Uuid::new_v4(), Uuid::new_v4());
    questions.save_visit(first).await?;
    questions.save_visit(first).await?;
    assert!(questions.has_visit(first).await?);
    assert!(!questions.has_visit(other).await?);
    Ok(())
}

#[tokio::test]
async fn save_question_of_post() -> anyhow::Result<()> {
    let Some(store) = connect_store().await else {
        return Ok(());
    };
    let posts = SurrealPostRepository::new(store);
    let owner = Uuid::new_v4();
    let draft = PostDraft {
        question_id: Some(Uuid::new_v4()),
        angle: Some(ProductAngle::Moment),
        ..PostDraft::default()
    };
    let post = posts.create_post(owner, &draft).await?;
    posts.save_post(&post).await?;
    let found = posts.find_post(owner, post.id).await?;
    let found = found.map(|post| (post.question_id, post.angle));
    assert_eq!(found, Some((draft.question_id, draft.angle)));
    let listed = posts.list_posts(owner).await?;
    assert_eq!(listed[0].angle, draft.angle);
    Ok(())
}
