use kilat_core::domain::account::MemberRole;
use kilat_core::domain::error::DomainError;
use serde::Serialize;
use uuid::Uuid;

use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct ProjectPerson {
    pub id: Uuid,
    pub email: String,
    #[serde(skip)]
    pub is_owner: bool,
}

pub async fn list_people(
    state: &AppState,
    workspace_id: Uuid,
) -> Result<Vec<ProjectPerson>, DomainError> {
    let accounts = &state.accounts;
    if accounts.catalog_id != Some(workspace_id) {
        let team = accounts.service.list_team(workspace_id).await?;
        let people = team.into_iter().map(|person| ProjectPerson {
            id: person.id,
            email: person.email,
            is_owner: person.role == MemberRole::Owner,
        });
        return Ok(people.collect());
    }
    let mut people = Vec::new();
    for email in &accounts.team_emails {
        if let Some(person) = accounts.service.find_staff_person(email).await? {
            people.push(ProjectPerson {
                id: person.id,
                email: person.email,
                is_owner: true,
            });
        }
    }
    people.sort_by(|one, other| one.email.cmp(&other.email));
    Ok(people)
}
