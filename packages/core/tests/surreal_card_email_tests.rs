#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use chrono::Utc;
use futures_util::future::join_all;
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::card_email::{
    CardEmail, CardEmailRepository, EmailStart, EmailState, MOST_FIRST_EMAILS,
};
use kilat_core::domain::email_words::EmailWords;
use kilat_core::domain::project::{Project, ProjectDraft, ProjectTemplate};
use kilat_core::domain::project_card::{CardFields, CardSpot, ProjectCard};
use kilat_core::domain::project_port::ProjectRepository;
use uuid::Uuid;

struct EmailWorld {
    projects: SurrealFolderRepository,
    workspace_id: Uuid,
    project: Project,
}

impl EmailWorld {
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

    async fn add_card(&self, email: &str) -> ProjectCard {
        let fields = CardFields {
            title: "Fern Hotel".to_string(),
            email: email.to_string(),
            ..CardFields::default()
        };
        let spot = CardSpot::build((self.project.id, self.project.statuses[0].id));
        let card = self.projects.create_card(spot, &fields).await;
        card.unwrap().unwrap()
    }

    async fn start(&self, email: &CardEmail) -> EmailStart {
        let start = self.projects.start_email(self.workspace_id, email);
        start.await.unwrap()
    }

    async fn write(&self, card: &ProjectCard, turn: i64) -> CardEmail {
        let email = CardEmail::build((card, None), turn);
        assert_eq!(self.start(&email).await, EmailStart::Started);
        let email = CardEmail {
            state: EmailState::Ready,
            words: EmailWords {
                subject: "Two bags".to_string(),
                text: "Can we meet?".to_string(),
            },
            site_text: Some("Breakfast from farms".to_string()),
            ..email
        };
        self.projects.save_email(&email).await.unwrap();
        email
    }
}

#[tokio::test]
async fn save_one_send() {
    let Some(world) = EmailWorld::build().await else {
        return;
    };
    let card = world.add_card("Hello@Fern.com").await;
    let email = world.write(&card, 1).await;
    let found = world.projects.find_email(card.id).await.unwrap().unwrap();
    assert_eq!(
        (&found.words, &found.site_text),
        (&email.words, &email.site_text)
    );
    assert_eq!(found.state, EmailState::Ready);
    assert!(world.projects.save_sent((card.id, 1)).await.unwrap());
    assert!(!world.projects.save_sent((card.id, 1)).await.unwrap());
    let changed = CardEmail {
        words: EmailWords::default(),
        ..email.clone()
    };
    world.projects.save_email(&changed).await.unwrap();
    let found = world.projects.find_email(card.id).await.unwrap().unwrap();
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
    assert_eq!(world.projects.find_email(card.id).await.unwrap(), None);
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
    world.write(&sent, 1).await;
    world.projects.save_sent((sent.id, 1)).await.unwrap();
    world.write(&open, 1).await;
    for card in [&sent, &open] {
        world
            .projects
            .delete_card(world.project.id, card.id)
            .await
            .unwrap();
    }
    assert_eq!(world.projects.find_email(open.id).await.unwrap(), None);
    let found = world.projects.find_email(sent.id).await.unwrap().unwrap();
    assert_eq!(
        (found.words, found.site_text),
        (EmailWords::default(), None)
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
