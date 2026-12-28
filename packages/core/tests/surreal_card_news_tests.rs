#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use chrono::{Days, Duration, Utc};
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::card_news::{CardNews, CardNewsRepository, NewsKind};
use kilat_core::domain::project::{Project, ProjectDraft, ProjectTemplate};
use kilat_core::domain::project_card::{CardFields, CardSpot, ProjectCard};
use kilat_core::domain::project_port::ProjectRepository;
use uuid::Uuid;

struct NewsWorld {
    projects: SurrealFolderRepository,
    workspace_id: Uuid,
    project: Project,
}

impl NewsWorld {
    async fn build() -> Option<Self> {
        let world = BrandWorld::build().await?;
        let projects = SurrealFolderRepository::new(world.store.clone());
        let draft = ProjectDraft {
            name: "Sales".to_string(),
            short_name: "SAL".to_string(),
            template: ProjectTemplate::Sales,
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

    async fn add_card(&self, title: &str, late: Option<u64>) -> ProjectCard {
        let today = Utc::now().date_naive();
        let fields = CardFields {
            title: title.to_string(),
            day: late.map(|late| today - Days::new(late)),
            ..CardFields::default()
        };
        let spot = CardSpot::build((self.project.id, self.project.statuses[1].id));
        let card = self.projects.create_card(spot, &fields).await;
        card.unwrap().unwrap()
    }

    fn build_news(&self, (card_id, person_id): (Uuid, Uuid), kind: NewsKind) -> CardNews {
        CardNews {
            kind,
            person_id,
            workspace_id: self.workspace_id,
            project_id: self.project.id,
            card_id,
            from_id: None,
            note_id: (kind == NewsKind::Note).then(Uuid::new_v4),
            text: String::new(),
            created_at: Utc::now(),
        }
    }

    async fn count_news(&self, person_id: Uuid) -> usize {
        self.projects.list_news(person_id).await.unwrap().len()
    }
}

#[tokio::test]
async fn list_cards_of_account() {
    let Some(world) = NewsWorld::build().await else {
        return;
    };
    for (title, late) in [("None", None), ("Today", Some(0)), ("Late", Some(3))] {
        world.add_card(title, late).await;
    }
    let today = Utc::now().date_naive();
    let list = async |id| {
        let cards = world.projects.list_due_cards(id, today).await.unwrap();
        let titles = cards.into_iter().map(|card| card.fields.title);
        titles.collect::<Vec<String>>()
    };
    assert_eq!(list(world.workspace_id).await, ["Late", "Today"]);
    assert!(list(Uuid::new_v4()).await.is_empty());
    let yesterday = world
        .projects
        .list_due_cards(world.workspace_id, today - Days::new(1));
    assert_eq!(yesterday.await.unwrap().len(), 1);
    let project = Project {
        archived_at: Some(Utc::now()),
        ..world.project.clone()
    };
    assert!(world.projects.save_project(&project).await.unwrap());
    assert!(list(world.workspace_id).await.is_empty());
}

#[tokio::test]
async fn save_and_delete_news() {
    let Some(world) = NewsWorld::build().await else {
        return;
    };
    let card = world.add_card("Pine Coworking", None).await;
    let [mia, robin] = [Uuid::new_v4(), Uuid::new_v4()];
    let note = world.build_news((card.id, mia), NewsKind::Note);
    let given = world.build_news((card.id, mia), NewsKind::Given);
    let other = world.build_news((card.id, robin), NewsKind::Given);
    let projects = &world.projects;
    for news in [&note, &given, &given, &other] {
        projects.save_news(news).await.unwrap();
    }
    assert_eq!(
        projects.list_news(mia).await.unwrap(),
        [given, note.clone()]
    );
    projects
        .delete_note_news(note.note_id.unwrap())
        .await
        .unwrap();
    assert_eq!(world.count_news(mia).await, 1);
    projects.delete_card_news(card.id, Some(mia)).await.unwrap();
    assert_eq!(
        (world.count_news(mia).await, world.count_news(robin).await),
        (0, 1)
    );
    projects
        .delete_card(world.project.id, card.id)
        .await
        .unwrap();
    assert_eq!(world.count_news(robin).await, 0);
}

#[tokio::test]
async fn take_unsent_news_once() {
    let Some(world) = NewsWorld::build().await else {
        return;
    };
    let card = world.add_card("Pine Coworking", None).await;
    let mia = Uuid::new_v4();
    let given = world.build_news((card.id, mia), NewsKind::Given);
    let note = world.build_news((card.id, mia), NewsKind::Note);
    let projects = &world.projects;
    projects.save_news(&given).await.unwrap();
    projects.save_news(&note).await.unwrap();
    let since = Utc::now() - Duration::hours(1);
    let unsent = projects.list_unsent_news(since).await.unwrap();
    assert!(unsent.contains(&given) && !unsent.contains(&note));
    let late = projects.take_unsent_news(mia, Utc::now()).await;
    assert!(late.unwrap().is_empty());
    let taken = projects.take_unsent_news(mia, since).await.unwrap();
    assert_eq!(taken, std::slice::from_ref(&given));
    assert!(projects
        .take_unsent_news(mia, since)
        .await
        .unwrap()
        .is_empty());
    assert_eq!(world.count_news(mia).await, 2);
    projects.save_news(&given).await.unwrap();
    assert_eq!(
        projects.take_unsent_news(mia, since).await.unwrap(),
        [given]
    );
}
