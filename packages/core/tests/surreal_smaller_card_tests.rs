#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use chrono::Utc;
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::card_event::{CardEvent, CardEventRepository, CardStep};
use kilat_core::domain::project::{Project, ProjectDraft, ProjectTemplate};
use kilat_core::domain::project_card::{CardFields, CardMove, CardSpot, ProjectCard};
use kilat_core::domain::project_port::ProjectRepository;
use uuid::Uuid;

struct World {
    projects: SurrealFolderRepository,
    workspace_id: Uuid,
    project: Project,
}

impl World {
    async fn build() -> Option<Self> {
        let world = BrandWorld::build().await?;
        let projects = SurrealFolderRepository::new(world.store.clone());
        let draft = ProjectDraft {
            name: "Website".to_string(),
            short_name: "WEB".to_string(),
            template: ProjectTemplate::Development,
        };
        let project = draft.build_project("USD", Utc::now()).unwrap();
        let workspace_id = Uuid::new_v4();
        let end = projects.create_project(workspace_id, &project).await;
        end.unwrap();
        Some(Self {
            projects,
            workspace_id,
            project,
        })
    }

    async fn try_add(&self, title: &str, main_id: Option<Uuid>) -> Option<ProjectCard> {
        let fields = CardFields {
            title: title.to_string(),
            ..CardFields::default()
        };
        let spot = CardSpot {
            project_id: self.project.id,
            status_id: self.project.statuses[0].id,
            main_id,
        };
        self.projects.create_card(spot, &fields).await.unwrap()
    }

    async fn load(&self, card: &ProjectCard) -> Option<ProjectCard> {
        let found = self.projects.find_card(self.project.id, card.id);
        found.await.unwrap()
    }

    async fn count_events(&self, card: &ProjectCard) -> usize {
        self.projects.list_events(card.id).await.unwrap().len()
    }
}

#[tokio::test]
async fn save_status_of_smaller() {
    let Some(world) = World::build().await else {
        return;
    };
    let main = world.try_add("Open the page", None).await.unwrap();
    assert!(world.try_add("Lost", Some(Uuid::new_v4())).await.is_none());
    let small = world.try_add("Take the pictures", Some(main.id)).await;
    let small = small.unwrap();
    assert_eq!((small.main_id, small.old_status_id), (Some(main.id), None));
    let turn = CardMove {
        card_id: small.id,
        status_id: world.project.statuses[4].id,
        place: 0,
    };
    let is_moved = world.projects.move_card(world.project.id, turn).await;
    assert!(is_moved.unwrap());
    let moved = world.load(&small).await.unwrap();
    assert_eq!(moved.old_status_id, Some(small.status_id));
    let sums = world.projects.list_projects(world.workspace_id).await;
    assert_eq!(sums.unwrap()[0].open_count, 1);
}

#[tokio::test]
async fn delete_main_with_smaller() {
    let Some(world) = World::build().await else {
        return;
    };
    let main = world.try_add("Open the page", None).await.unwrap();
    let other = world.try_add("Other", None).await.unwrap();
    let small = world.try_add("Take the pictures", Some(main.id)).await;
    let small = small.unwrap();
    for card in [&small, &other] {
        let step = CardStep::build_note("Ready").unwrap();
        let event = CardEvent::build((card.id, None), step);
        world.projects.add_event(&event).await.unwrap();
    }
    let deleted = world.projects.delete_card(world.project.id, main.id);
    deleted.await.unwrap();
    assert!(world.load(&main).await.is_none());
    assert!(world.load(&small).await.is_none());
    assert_eq!(world.count_events(&small).await, 0);
    assert!(world.load(&other).await.is_some());
    assert_eq!(world.count_events(&other).await, 1);
}
