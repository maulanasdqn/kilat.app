use kilat_core::domain::error::DomainError;
use serde::Serialize;
use uuid::Uuid;

use crate::http::access::WorkspaceMember;
use crate::http::AppState;

#[derive(Serialize, utoipa::ToSchema)]
pub struct ProjectPerson {
    pub id: Uuid,
    pub email: String,
}

pub async fn list_people(
    state: &AppState,
    member: &WorkspaceMember,
) -> Result<Vec<ProjectPerson>, DomainError> {
    let accounts = &state.accounts;
    if accounts.catalog_id != Some(member.workspace_id) {
        let team = accounts.service.list_team(member.workspace_id).await?;
        let people = team.into_iter().map(|person| ProjectPerson {
            id: person.id,
            email: person.email,
        });
        return Ok(people.collect());
    }
    let mut people = Vec::new();
    for email in &accounts.team_emails {
        if let Some(person) = accounts.service.find_staff_person(email).await? {
            people.push(ProjectPerson {
                id: person.id,
                email: person.email,
            });
        }
    }
    people.sort_by(|one, other| one.email.cmp(&other.email));
    Ok(people)
}
