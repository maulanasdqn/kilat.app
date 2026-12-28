#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use chrono::Utc;
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::card_event::{CardEvent, CardEventRepository, CardStep};
use kilat_core::domain::project::{ProjectDraft, ProjectTemplate};
use kilat_core::domain::project_card::{CardFields, CardSpot, ProjectCard};
use kilat_core::domain::project_port::ProjectRepository;
use uuid::Uuid;

async fn add_card(projects: &SurrealFolderRepository) -> ProjectCard {
    let draft = ProjectDraft {
        name: "Sales".to_string(),
        short_name: "SAL".to_string(),
        template: ProjectTemplate::Sales,
    };
    let project = draft.build_project("USD", Utc::now()).unwrap();
    let end = projects.create_project(Uuid::new_v4(), &project).await;
    end.unwrap();
    let fields = CardFields {
        title: "One".to_string(),
        ..CardFields::default()
    };
    let spot = CardSpot::build((project.id, project.statuses[1].id));
    let card = projects.create_card(spot, &fields).await;
    card.unwrap().unwrap()
}

async fn add_events(projects: &SurrealFolderRepository, card_id: Uuid) -> [CardEvent; 2] {
    let status = "Emailed".to_string();
    let first = CardEvent::build((card_id, None), CardStep::Added { status });
    let note = CardStep::build_note("They want a sample").unwrap();
    let note = CardEvent::build((card_id, Some(Uuid::new_v4())), note);
    for event in [&first, &note] {
        assert!(projects.add_event(event).await.unwrap());
    }
    [first, note]
}

#[tokio::test]
async fn save_events_of_card() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let projects = SurrealFolderRepository::new(world.store.clone());
    let card = add_card(&projects).await;
    let [first, note] = add_events(&projects, card.id).await;
    let person_id = note.person_id.unwrap();
    let events = projects.list_events(card.id).await.unwrap();
    assert_eq!(events, vec![first.clone(), note.clone()]);
    for (id, person_id) in [(note.id, Uuid::new_v4()), (first.id, person_id)] {
        let is_gone = projects.delete_note((card.id, id), person_id).await;
        assert!(!is_gone.unwrap());
    }
    let is_gone = projects.delete_note((card.id, note.id), person_id).await;
    assert!(is_gone.unwrap());
}

#[tokio::test]
async fn delete_events_with_card() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let projects = SurrealFolderRepository::new(world.store.clone());
    let card = add_card(&projects).await;
    add_events(&projects, card.id).await;
    let other = projects.delete_card(Uuid::new_v4(), card.id).await;
    other.unwrap();
    assert_eq!(projects.list_events(card.id).await.unwrap().len(), 2);
    let own = projects.delete_card(card.project_id, card.id).await;
    own.unwrap();
    assert!(projects.list_events(card.id).await.unwrap().is_empty());
}
