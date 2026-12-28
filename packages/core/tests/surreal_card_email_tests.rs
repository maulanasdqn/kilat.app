#![allow(clippy::unwrap_used)]

mod brand_world;
mod email_world;

use email_world::EmailWorld;
use futures_util::future::join_all;
use kilat_core::domain::card_email::{
    CardEmail, CardEmailRepository, EmailStart, EmailState, MOST_FIRST_EMAILS,
};
use kilat_core::domain::email_words::EmailWords;
use kilat_core::domain::project_card::CardChange;
use kilat_core::domain::project_port::ProjectRepository;
use uuid::Uuid;

#[tokio::test]
async fn save_one_send() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let card = world.add_card("Hello@Fern.com").await;
    let email = world.write(&card, 1).await;
    let found = world.find(&card).await.unwrap();
    assert_eq!(
        (&found.words, &found.site_text),
        (&email.words, &email.site_text)
    );
    assert_eq!(found.state, EmailState::Ready);
    assert!(world.send(&email).await);
    assert!(!world.send(&email).await);
    let changed = CardEmail {
        words: EmailWords::default(),
        ..email.clone()
    };
    world.projects.save_email(&changed).await.unwrap();
    let found = world.find(&card).await.unwrap();
    assert_eq!(found.words, email.words);
    assert!(found.sent_at.is_some());
    assert_eq!(world.start(&email).await, EmailStart::Closed);
    let book = world
        .projects
        .load_address(world.workspace_id, "hello@fern.com");
    assert_eq!(book.await.unwrap().sent_count, 1);
}

#[tokio::test]
async fn close_one_address() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let (card, same) = (
        world.add_card("hello@fern.com").await,
        world.add_card("HELLO@fern.com").await,
    );
    world.write(&card, 1).await;
    for _ in 0..2 {
        let saved = world.projects.save_no(world.workspace_id, &card).await;
        saved.unwrap();
    }
    assert_eq!(world.find(&card).await, None);
    let email = CardEmail::build((&same, None), 1);
    assert_eq!(world.start(&email).await, EmailStart::Closed);
    let other = world
        .projects
        .load_address(Uuid::new_v4(), "hello@fern.com");
    assert!(!other.await.unwrap().has_no);
}

#[tokio::test]
async fn stop_after_twenty() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let mut emails = Vec::new();
    for number in 0..=MOST_FIRST_EMAILS {
        let card = world.add_card(&format!("a@hotel{number}.com")).await;
        emails.push(CardEmail::build((&card, None), 1));
    }
    let starts = join_all(emails.iter().map(|email| world.start(email))).await;
    let full = starts.iter().filter(|start| **start == EmailStart::Full);
    assert_eq!(full.count(), 1, "{starts:?}");
    let first = starts
        .iter()
        .position(|start| *start == EmailStart::Started);
    let again = &emails[first.unwrap()];
    assert_eq!(world.start(again).await, EmailStart::Running);
}

#[tokio::test]
async fn delete_card_emails() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let (sent, open) = (
        world.add_card("a@fern.com").await,
        world.add_card("b@fern.com").await,
    );
    let email = CardEmail {
        own_words: Some(EmailWords::default()),
        website: Some("fern.com".to_string()),
        ..world.write(&sent, 1).await
    };
    world.projects.save_email(&email).await.unwrap();
    let found = world.find(&sent).await.unwrap();
    assert_eq!(found.website.as_deref(), Some("fern.com"));
    assert!(world.send(&email).await);
    world.write(&open, 1).await;
    for card in [&sent, &open] {
        world
            .projects
            .delete_card(world.project.id, card.id)
            .await
            .unwrap();
    }
    assert_eq!(world.find(&open).await, None);
    let found = world.find(&sent).await.unwrap();
    assert_eq!(
        (found.words, found.own_words, found.site_text, found.website),
        (EmailWords::default(), None, None, None)
    );
    let book = world
        .projects
        .load_address(world.workspace_id, "a@fern.com");
    assert_eq!(book.await.unwrap().sent_count, 1);
}

#[tokio::test]
async fn save_postal_address() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let (projects, id) = (&world.projects, world.workspace_id);
    assert_eq!(projects.find_postal_address(id).await.unwrap(), None);
    projects
        .save_postal_address(id, "14 Harbor Street")
        .await
        .unwrap();
    let found = projects.find_postal_address(id).await.unwrap();
    assert_eq!(found.as_deref(), Some("14 Harbor Street"));
}

#[tokio::test]
async fn save_own_words() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let card = world.add_card("bakery@gmail.com").await;
    let change = serde_json::Map::from_iter([("website".to_string(), "fern.com".into())]);
    let change = CardChange(change);
    let saved = world.projects.save_card(card.id, &change);
    saved.await.unwrap();
    let found = world.projects.find_card(world.project.id, card.id).await;
    let found = found.unwrap().unwrap();
    assert_eq!(found.fields.website.as_deref(), Some("fern.com"));
    let email = world.write(&card, 1).await;
    let words = EmailWords {
        text: "Can we call?".to_string(),
        ..email.words.clone()
    };
    let own = email.build_changed(words.clone());
    world.projects.save_email(&own).await.unwrap();
    let again = world.find(&card).await.unwrap().build_again(None);
    assert_eq!(world.start(&again).await, EmailStart::Started);
    let found = world.find(&card).await.unwrap();
    assert_eq!(found.own_words.as_ref(), Some(&words));
    let back = found.build_changed(EmailWords::default());
    world.projects.save_email(&back).await.unwrap();
    assert_eq!(world.find(&card).await.unwrap().own_words, None);
}
