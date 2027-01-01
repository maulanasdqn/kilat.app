use async_trait::async_trait;
use uuid::Uuid;

use super::{lock, MemoryFolderRepository};
use crate::domain::company_contact::is_same_site;
use crate::domain::port::Result;
use crate::domain::project::ProjectTemplate;
use crate::domain::project_card::ProjectCard;
use crate::domain::project_port::{CompanyKey, CompanyRepository};

#[async_trait]
impl CompanyRepository for MemoryFolderRepository {
    async fn list_company_cards(
        &self,
        workspace_id: Uuid,
        key: &CompanyKey,
    ) -> Result<Vec<ProjectCard>> {
        let projects = lock(&self.projects).clone();
        let own = projects.iter().filter(|row| {
            let is_sales = row.project.template == ProjectTemplate::Sales;
            row.workspace_id == workspace_id && is_sales && row.project.archived_at.is_none()
        });
        let ids: Vec<Uuid> = own.map(|row| row.project.id).collect();
        let is_match = |card: &&ProjectCard| {
            let website = card.fields.find_website();
            ids.contains(&card.project_id)
                && (key.shop_id.is_some() && card.fields.shop_id == key.shop_id
                    || is_same_site(website.as_deref(), &key.domain))
        };
        let cards = lock(&self.cards);
        Ok(cards.iter().filter(is_match).cloned().collect())
    }
}
