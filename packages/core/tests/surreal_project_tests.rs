#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use chrono::{NaiveDate, Utc};
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::project::{
    PartDraft, Project, ProjectColor, ProjectDraft, ProjectTemplate,
};
use kilat_core::domain::project_card::{CardChange, CardFields, CardMove, CardSpot, ProjectCard};
use kilat_core::domain::project_port::{ProjectEnd, ProjectRepository};
use serde_json::json;
use uuid::Uuid;

struct ProjectWorld {
    projects: SurrealFolderRepository,
    workspace_id: Uuid,
    project: Project,
}

fn build_project(short_name: &str) -> Project {
    let draft = ProjectDraft {
        name: "Sales".to_string(),
        short_name: short_name.to_string(),
        template: ProjectTemplate::Sales,
    };
    draft.build_project("USD", Utc::now()).unwrap()
}

impl ProjectWorld {
    async fn build() -> Option<Self> {
        let world = BrandWorld::build().await?;
        let projects = SurrealFolderRepository::new(world.store.clone());
        let workspace_id = Uuid::new_v4();
        let project = build_project("SAL");
        let end = projects.create_project(workspace_id, &project).await;
        assert_eq!(end.unwrap(), ProjectEnd::Saved);
        Some(Self {
            projects,
            workspace_id,
            project,
        })
    }

    async fn load(&self) -> Project {
        let id = self.project.id;
        let found = self.projects.find_project(self.workspace_id, id).await;
        found.unwrap().unwrap()
    }

    async fn add_card(&self, title: &str, place: usize) -> ProjectCard {
        let fields = CardFields {
            title: title.to_string(),
            value: Some(100_000),
            ..CardFields::default()
        };
        let spot = CardSpot::build((self.project.id, self.project.statuses[place].id));
        let card = self.projects.create_card(spot, &fields).await;
        card.unwrap().unwrap()
    }

    async fn list_column(&self, place: usize) -> Vec<i64> {
        let cards = self.projects.list_cards(self.project.id).await.unwrap();
        let status = self.project.statuses[place].id;
        let cards = cards.iter().filter(|card| card.status_id == status);
        cards.map(|card| card.number).collect()
    }

    async fn move_card(&self, card: &ProjectCard, (status, place): (usize, usize)) {
        let turn = CardMove {
            card_id: card.id,
            status_id: self.project.statuses[status].id,
            place,
        };
        let moved = self.projects.move_card(self.project.id, turn).await;
        assert!(moved.unwrap());
    }
}

#[tokio::test]
async fn hold_projects_of_account() {
    let Some(world) = ProjectWorld::build().await else {
        return;
    };
    let same = build_project("SAL");
    let end = world.projects.create_project(world.workspace_id, &same);
    assert_eq!(end.await.unwrap(), ProjectEnd::Known);
    let other = Uuid::new_v4();
    let id = world.project.id;
    assert!(world
        .projects
        .find_project(other, id)
        .await
        .unwrap()
        .is_none());
    assert!(world
        .projects
        .list_projects(other)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(world.load().await.statuses, world.project.statuses);
}

#[tokio::test]
async fn count_numbers_once() {
    let Some(world) = ProjectWorld::build().await else {
        return;
    };
    let (one, two, three) = tokio::join!(
        world.add_card("One", 0),
        world.add_card("Two", 0),
        world.add_card("Three", 0),
    );
    let mut numbers = vec![one.number, two.number, three.number];
    numbers.sort_unstable();
    assert_eq!(numbers, vec![1, 2, 3]);
    let id = world.project.id;
    world.projects.delete_card(id, three.id).await.unwrap();
    assert_eq!(world.add_card("Four", 0).await.number, 4);
}

#[tokio::test]
async fn move_cards_between_columns() {
    let Some(world) = ProjectWorld::build().await else {
        return;
    };
    let one = world.add_card("One", 0).await;
    let two = world.add_card("Two", 0).await;
    world.add_card("Three", 1).await;
    assert_eq!(world.list_column(0).await, vec![2, 1]);
    world.move_card(&one, (0, 0)).await;
    assert_eq!(world.list_column(0).await, vec![1, 2]);
    world.move_card(&two, (1, 9)).await;
    assert_eq!(world.list_column(1).await, vec![3, 2]);
    world.move_card(&one, (1, 1)).await;
    assert_eq!(world.list_column(1).await, vec![3, 1, 2]);
    world.move_card(&one, (4, 0)).await;
    let sums = world.projects.list_projects(world.workspace_id).await;
    let sums = sums.unwrap();
    assert_eq!((sums[0].open_count, sums[0].open_value), (2, 200_000));
}

async fn move_new_card(world: &ProjectWorld, project: &Project, label: Uuid) {
    let mut card = world.add_card("One", 1).await;
    let turn = CardMove {
        card_id: card.id,
        status_id: project.statuses[4].id,
        place: 0,
    };
    assert!(world.projects.move_card(project.id, turn).await.unwrap());
    card.fields.label_ids = vec![label];
    let wanted = CardChange(serde_json::from_value(json!({ "label_ids": [] })).unwrap());
    let change = card.fields.build_change(&wanted);
    world.projects.save_card(card.id, &change).await.unwrap();
    let saved = world.projects.find_card(project.id, card.id).await;
    assert_eq!(saved.unwrap().unwrap().fields, card.fields);
}

#[tokio::test]
async fn move_cards_of_status() {
    let Some(world) = ProjectWorld::build().await else {
        return;
    };
    let draft = PartDraft {
        name: "Sample sent".to_string(),
        color: ProjectColor::Purple,
    };
    let mut project = world.load().await;
    project.add_status(&draft).unwrap();
    let label = project.add_label(&draft).unwrap();
    assert!(world.projects.save_project(&project).await.unwrap());
    assert!(!world.projects.save_project(&project).await.unwrap());
    let own = project.statuses[4].id;
    move_new_card(&world, &project, label).await;
    let mut project = world.load().await;
    project.remove_label(label);
    assert!(world.projects.save_project(&project).await.unwrap());
    let mut project = world.load().await;
    let first = project.statuses[0].id;
    project.remove_status(own, Some(first)).unwrap();
    assert!(!world
        .projects
        .delete_status(&project, (own, None))
        .await
        .unwrap());
    let pair = (own, Some(first));
    assert!(world.projects.delete_status(&project, pair).await.unwrap());
    let cards = world.projects.list_cards(project.id).await.unwrap();
    assert_eq!(cards[0].status_id, first);
    assert!(cards[0].fields.label_ids.is_empty());
    assert_eq!(world.load().await.statuses.len(), 6);
}

#[tokio::test]
async fn hold_day_of_card() {
    let Some(world) = ProjectWorld::build().await else {
        return;
    };
    let card = world.add_card("One", 0).await;
    for day in [NaiveDate::from_ymd_opt(2027, 1, 5), None] {
        let body = CardChange(serde_json::Map::from_iter([(
            "day".to_string(),
            json!(day),
        )]));
        world.projects.save_card(card.id, &body).await.unwrap();
        let cards = world.projects.list_cards(world.project.id).await.unwrap();
        assert_eq!(cards[0].fields.day, day);
        assert_eq!(cards[0].fields.value, Some(100_000));
    }
}
