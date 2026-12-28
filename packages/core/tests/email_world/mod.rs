use chrono::Utc;
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::card_email::{CardEmail, CardEmailRepository, EmailStart, EmailState};
use kilat_core::domain::email_words::EmailWords;
use kilat_core::domain::project::{Project, ProjectDraft, ProjectTemplate};
use kilat_core::domain::project_card::{CardFields, CardSpot, ProjectCard};
use kilat_core::domain::project_port::ProjectRepository;
use uuid::Uuid;

use crate::brand_world::BrandWorld;

pub struct EmailWorld {
    pub projects: SurrealFolderRepository,
    pub workspace_id: Uuid,
    pub project: Project,
}

impl EmailWorld {
    pub async fn build() -> Option<Self> {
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

    pub async fn add_card(&self, email: &str) -> ProjectCard {
        let fields = CardFields {
            title: "Fern Hotel".to_string(),
            email: email.to_string(),
            ..CardFields::default()
        };
        let spot = CardSpot::build((self.project.id, self.project.statuses[0].id));
        let card = self.projects.create_card(spot, &fields).await;
        card.unwrap().unwrap()
    }

    pub async fn start(&self, email: &CardEmail) -> EmailStart {
        let start = self.projects.start_email(self.workspace_id, email);
        start.await.unwrap()
    }

    pub async fn write(&self, card: &ProjectCard, turn: i64) -> CardEmail {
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

    pub async fn send(&self, email: &CardEmail) -> bool {
        self.projects.save_sent(email).await.unwrap()
    }

    pub async fn find(&self, card: &ProjectCard) -> Option<CardEmail> {
        let pair = (card.id, card.fields.email.as_str());
        self.projects.find_email(pair).await.unwrap()
    }
}
