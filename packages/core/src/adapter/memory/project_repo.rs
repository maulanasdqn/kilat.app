use std::cmp::Reverse;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::folder_repo::OwnedProject;
use super::{lock, MemoryFolderRepository};
use crate::domain::port::Result;
use crate::domain::project::Project;
use crate::domain::project_card::{CardChange, CardFields, CardMove, CardSpot, ProjectCard};
use crate::domain::project_port::{CardSum, ProjectEnd, ProjectRepository, ProjectSum};

impl MemoryFolderRepository {
    fn has_version(&self, project: &Project) -> bool {
        let is_same = |row: &Project| row.id == project.id && row.version == project.version;
        lock(&self.projects).iter().any(|row| is_same(&row.project))
    }

    fn save_version(&self, project: &Project) {
        let mut projects = lock(&self.projects);
        let rows = projects.iter_mut();
        for row in rows.filter(|row| row.project.id == project.id) {
            row.project = Project {
                version: project.version + 1,
                ..project.clone()
            };
        }
    }

    fn take_number(&self, (project_id, status_id): (Uuid, Uuid)) -> Option<i64> {
        let mut projects = lock(&self.projects);
        let mut rows = projects.iter_mut();
        let row = rows.find(|row| row.project.id == project_id)?;
        row.project.find_status(status_id)?;
        row.last_number += 1;
        Some(row.last_number)
    }

    fn list_column(&self, project_id: Uuid, status_id: Uuid) -> Vec<ProjectCard> {
        let cards = lock(&self.cards);
        let rows = cards.iter().filter(|card| card.project_id == project_id);
        let rows = rows.filter(|card| card.status_id == status_id);
        let mut rows: Vec<ProjectCard> = rows.cloned().collect();
        rows.sort_by_key(|card| card.place);
        rows
    }

    fn save_places(&self, rows: &[ProjectCard]) {
        let mut cards = lock(&self.cards);
        for (place, row) in rows.iter().enumerate() {
            for card in cards.iter_mut().filter(|card| card.id == row.id) {
                if card.status_id != row.status_id {
                    card.moved_at = Utc::now();
                    card.old_status_id = Some(card.status_id);
                }
                card.status_id = row.status_id;
                card.place = i64::try_from(place).unwrap_or(i64::MAX);
            }
        }
    }
}

#[async_trait]
impl ProjectRepository for MemoryFolderRepository {
    async fn list_projects(&self, workspace_id: Uuid) -> Result<Vec<ProjectSum>> {
        let projects = lock(&self.projects).clone();
        let cards = lock(&self.cards).clone();
        let own = projects
            .into_iter()
            .filter(|row| row.workspace_id == workspace_id);
        let mut sums: Vec<ProjectSum> = own
            .map(|row| {
                let cards = cards
                    .iter()
                    .filter(|card| card.project_id == row.project.id);
                let cards = cards.map(|card| CardSum {
                    status_id: card.status_id,
                    value: card.fields.value,
                    main_id: card.main_id,
                });
                let cards: Vec<CardSum> = cards.collect();
                ProjectSum::build(row.project, &cards)
            })
            .collect();
        sums.sort_by_key(|sum| Reverse(sum.project.created_at));
        Ok(sums)
    }

    async fn find_project(&self, workspace_id: Uuid, id: Uuid) -> Result<Option<Project>> {
        let projects = lock(&self.projects);
        let mut rows = projects
            .iter()
            .filter(|row| row.workspace_id == workspace_id);
        let found = rows.find(|row| row.project.id == id);
        Ok(found.map(|row| row.project.clone()))
    }

    async fn create_project(&self, workspace_id: Uuid, project: &Project) -> Result<ProjectEnd> {
        let mut projects = lock(&self.projects);
        let mut own = projects
            .iter()
            .filter(|row| row.workspace_id == workspace_id);
        if own.any(|row| row.project.short_name == project.short_name) {
            return Ok(ProjectEnd::Known);
        }
        projects.push(OwnedProject {
            workspace_id,
            last_number: 0,
            project: project.clone(),
        });
        Ok(ProjectEnd::Saved)
    }

    async fn save_project(&self, project: &Project) -> Result<bool> {
        if !self.has_version(project) {
            return Ok(false);
        }
        self.save_version(project);
        let is_known = |id: &Uuid| project.labels.iter().any(|label| label.id == *id);
        let mut cards = lock(&self.cards);
        for card in cards
            .iter_mut()
            .filter(|card| card.project_id == project.id)
        {
            card.fields.label_ids.retain(is_known);
        }
        Ok(true)
    }

    async fn delete_status(
        &self,
        project: &Project,
        (from, to): (Uuid, Option<Uuid>),
    ) -> Result<bool> {
        let old = self.list_column(project.id, from);
        if !self.has_version(project) || (to.is_none() && !old.is_empty()) {
            return Ok(false);
        }
        self.save_version(project);
        if let Some(status_id) = to {
            let mut rows = self.list_column(project.id, status_id);
            rows.extend(
                old.into_iter()
                    .map(|card| ProjectCard { status_id, ..card }),
            );
            self.save_places(&rows);
        }
        Ok(true)
    }

    async fn list_cards(&self, project_id: Uuid) -> Result<Vec<ProjectCard>> {
        let cards = lock(&self.cards);
        let rows = cards.iter().filter(|card| card.project_id == project_id);
        let mut rows: Vec<ProjectCard> = rows.cloned().collect();
        rows.sort_by_key(|card| (card.place, Reverse(card.number)));
        Ok(rows)
    }

    async fn find_card(&self, project_id: Uuid, id: Uuid) -> Result<Option<ProjectCard>> {
        let cards = lock(&self.cards);
        let mut rows = cards.iter().filter(|card| card.project_id == project_id);
        Ok(rows.find(|card| card.id == id).cloned())
    }

    async fn create_card(
        &self,
        spot: CardSpot,
        fields: &CardFields,
    ) -> Result<Option<ProjectCard>> {
        let pair = (spot.project_id, spot.status_id);
        let Some(number) = self.take_number(pair) else {
            return Ok(None);
        };
        let first = self.list_column(pair.0, pair.1);
        let card = ProjectCard {
            id: Uuid::new_v4(),
            project_id: pair.0,
            number,
            status_id: pair.1,
            place: first.first().map_or(0, |card| card.place) - 1,
            main_id: spot.main_id,
            old_status_id: None,
            fields: fields.clone(),
            moved_at: Utc::now(),
            created_at: Utc::now(),
        };
        lock(&self.cards).push(card.clone());
        Ok(Some(card))
    }

    async fn save_card(&self, id: Uuid, change: &CardChange) -> Result<()> {
        let mut cards = lock(&self.cards);
        for row in cards.iter_mut().filter(|row| row.id == id) {
            row.fields = row.fields.build_changed(change)?;
        }
        Ok(())
    }

    async fn move_card(&self, project_id: Uuid, turn: CardMove) -> Result<bool> {
        let cards = self.list_cards(project_id).await?;
        let Some(card) = cards.into_iter().find(|card| card.id == turn.card_id) else {
            return Ok(false);
        };
        let mut rows = self.list_column(project_id, turn.status_id);
        rows.retain(|row| row.id != card.id);
        let place = turn.place.min(rows.len());
        let status_id = turn.status_id;
        rows.insert(place, ProjectCard { status_id, ..card });
        self.save_places(&rows);
        Ok(true)
    }

    async fn delete_card(&self, project_id: Uuid, id: Uuid) -> Result<()> {
        self.remove_card(project_id, id);
        Ok(())
    }
}
