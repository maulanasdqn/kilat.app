#![allow(clippy::unwrap_used)]

mod brand_world;

use brand_world::BrandWorld;
use chrono::Utc;
use kilat_core::adapter::surreal::SurrealFolderRepository;
use kilat_core::domain::project::{Project, ProjectDraft, ProjectTemplate};
use kilat_core::domain::project_card::{CardFields, CardSpot};
use kilat_core::domain::project_port::{CompanyKey, CompanyRepository, ProjectRepository};
use uuid::Uuid;

struct CompanyWorld {
    projects: SurrealFolderRepository,
    workspace_id: Uuid,
}

impl CompanyWorld {
    async fn add_project(&self, short_name: &str, template: ProjectTemplate) -> Project {
        let draft = ProjectDraft {
            name: short_name.to_string(),
            short_name: short_name.to_string(),
            template,
        };
        let project = draft.build_project("USD", Utc::now()).unwrap();
        let saved = self.projects.create_project(self.workspace_id, &project);
        saved.await.unwrap();
        project
    }

    async fn add_card(&self, project: &Project, fields: CardFields) {
        let spot = CardSpot::build((project.id, project.statuses[0].id));
        let card = self.projects.create_card(spot, &fields).await;
        assert!(card.unwrap().is_some());
    }

    async fn close_project(&self, project: Project) {
        let project = Project {
            archived_at: Some(Utc::now()),
            ..project
        };
        assert!(self.projects.save_project(&project).await.unwrap());
    }

    async fn list_titles(&self, workspace_id: Uuid, key: &CompanyKey) -> Vec<String> {
        let cards = self.projects.list_company_cards(workspace_id, key).await;
        let cards = cards.unwrap().into_iter();
        cards.map(|card| card.fields.title).collect()
    }
}

fn build_fields(title: &str, email: &str, website: Option<&str>) -> CardFields {
    CardFields {
        title: title.to_string(),
        email: email.to_string(),
        website: website.map(str::to_string),
        ..CardFields::default()
    }
}

fn build_shop_fields(shop_id: Option<Uuid>) -> CardFields {
    CardFields {
        shop_id,
        ..build_fields("shop", "", Some("other.example"))
    }
}

#[tokio::test]
async fn find_sales_companies() {
    let Some(world) = BrandWorld::build().await else {
        return;
    };
    let world = CompanyWorld {
        projects: SurrealFolderRepository::new(world.store.clone()),
        workspace_id: Uuid::new_v4(),
    };
    let key = CompanyKey {
        shop_id: Some(Uuid::new_v4()),
        domain: "www.harbor.example".to_string(),
    };
    let sales = world.add_project("SAL", ProjectTemplate::Sales).await;
    let work = world.add_project("DEV", ProjectTemplate::Development).await;
    let old = world.add_project("OLD", ProjectTemplate::Sales).await;
    let site = Some("harbor.example");
    let rows = [
        (&sales, build_shop_fields(key.shop_id)),
        (&sales, build_fields("site", "", site)),
        (&sales, build_fields("email", "Hi@Harbor.example", None)),
        (&sales, build_fields("none", "hi@harbor.example", Some(""))),
        (&sales, build_fields("empty", "", None)),
        (&work, build_fields("work", "", site)),
        (&old, build_fields("old", "", site)),
    ];
    for (project, fields) in rows {
        world.add_card(project, fields).await;
    }
    world.close_project(old).await;
    let titles = world.list_titles(world.workspace_id, &key).await;
    assert_eq!(titles, ["shop", "site", "email"]);
    let plain = CompanyKey {
        shop_id: None,
        ..key.clone()
    };
    let titles = world.list_titles(world.workspace_id, &plain).await;
    assert_eq!(titles, ["site", "email"]);
    assert!(world.list_titles(Uuid::new_v4(), &key).await.is_empty());
}
