use async_trait::async_trait;
use serde_json::json;
use uuid::Uuid;

use super::SurrealFolderRepository;
use crate::domain::port::Result;
use crate::domain::project_card::ProjectCard;
use crate::domain::project_port::{CompanyKey, CompanyRepository};
use crate::domain::shop::list_domain_forms;

const LIST_CARDS: &str = "LET $projects = (SELECT VALUE <string>record::id(id) FROM projects \
        WHERE account_id = fn::find_account($workspace_id) AND template = 'sales' \
        AND !archived_at); \
    SELECT *, record::id(id) AS id FROM project_cards WHERE project_id IN $projects \
        AND (($shop_id AND shop_id = $shop_id) OR website IN $hosts \
            OR ((website ?? NONE) = NONE \
                AND string::split(string::lowercase(email ?? ''), '@')[1] IN $hosts)) \
        ORDER BY created_at";

#[async_trait]
impl CompanyRepository for SurrealFolderRepository {
    async fn list_company_cards(
        &self,
        workspace_id: Uuid,
        key: &CompanyKey,
    ) -> Result<Vec<ProjectCard>> {
        let vars = json!({
            "workspace_id": workspace_id,
            "shop_id": key.shop_id,
            "hosts": list_domain_forms(&key.domain),
        });
        self.store.load_rows(LIST_CARDS, vars).await
    }
}
