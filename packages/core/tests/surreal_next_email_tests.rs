#![allow(clippy::unwrap_used)]

mod brand_world;
mod email_world;

use email_world::EmailWorld;
use kilat_core::domain::card_email::{CardEmailRepository, EmailStart};
use uuid::Uuid;

#[tokio::test]
async fn list_waiting_emails() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let (sent, open) = (
        world.add_card("a@fern.com").await,
        world.add_card("b@fern.com").await,
    );
    let first = world.write(&sent, 1).await;
    assert!(world.send(&first).await);
    world.write(&open, 1).await;
    let ids = [world.project.id];
    let list = async |cards: &[Uuid]| {
        let emails = world.projects.list_emails((&ids, cards)).await.unwrap();
        emails.iter().map(|email| email.card_id).collect::<Vec<_>>()
    };
    assert_eq!(list(&[]).await, [open.id]);
    assert_eq!(list(&[sent.id]).await, [sent.id, open.id]);
    let next = world.find(&sent).await.unwrap().build_next(None);
    assert_eq!(world.start(&next).await, EmailStart::Started);
    let found = world.find(&sent).await.unwrap();
    assert_eq!((found.turn, &found.last), (2, &next.last));
    assert_eq!(found.last.unwrap().words, first.words);
    let saved = world.projects.save_no(world.workspace_id, &open).await;
    saved.unwrap();
    let closed = world
        .projects
        .list_closed(world.workspace_id)
        .await
        .unwrap();
    assert_eq!(closed.len(), 1);
    assert_eq!(
        (closed[0].is_for(&open), closed[0].project_id),
        (true, ids[0])
    );
    assert_eq!(closed[0].company, "Fern Hotel");
}
