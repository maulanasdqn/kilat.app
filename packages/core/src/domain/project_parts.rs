use uuid::Uuid;

use super::error::DomainError;
use super::port::Result;
use super::project::{
    PartDraft, Project, ProjectLabel, ProjectStatus, ProjectTemplate, StatusType,
};

const MOST_STATUSES: usize = 20;
const MOST_LABELS: usize = 50;
const LONGEST_PART: usize = 30;
const FIXED_STATUS: &str = "This status comes from the template. You can change its name.";

fn build_missing(kind: &str, id: Uuid) -> DomainError {
    DomainError::NotFound(format!("{kind} {id}"))
}

fn build_error<T>(text: String) -> Result<T> {
    Err(DomainError::InvalidInput(text))
}

fn read_part_name<'a>(
    draft: &PartDraft,
    (kind, others): (&str, impl Iterator<Item = &'a str>),
) -> Result<String> {
    let name = draft.name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_PART {
        return build_error(format!("Write a name of 1 to {LONGEST_PART} characters."));
    }
    let key = name.to_lowercase();
    let mut others = others.map(str::to_lowercase);
    if others.any(|other| other == key) {
        return build_error(format!(
            "You have a {kind} \"{name}\". Write a different name."
        ));
    }
    Ok(name.to_string())
}

impl Project {
    #[must_use]
    pub fn find_status(&self, id: Uuid) -> Option<&ProjectStatus> {
        self.statuses.iter().find(|status| status.id == id)
    }

    #[must_use]
    pub fn find_first_status(&self) -> Option<&ProjectStatus> {
        let mut statuses = self.statuses.iter();
        let waiting = statuses.find(|status| status.status_type == StatusType::Waiting);
        waiting.or_else(|| self.statuses.first())
    }

    #[must_use]
    pub fn is_open_sales(&self) -> bool {
        self.template == ProjectTemplate::Sales && self.archived_at.is_none()
    }

    fn read_status_name(&self, draft: &PartDraft, own: Option<Uuid>) -> Result<String> {
        let others = self.statuses.iter().filter(|row| Some(row.id) != own);
        read_part_name(draft, ("status", others.map(|row| row.name.as_str())))
    }

    fn read_label_name(&self, draft: &PartDraft, own: Option<Uuid>) -> Result<String> {
        let others = self.labels.iter().filter(|row| Some(row.id) != own);
        read_part_name(draft, ("label", others.map(|row| row.name.as_str())))
    }

    pub fn add_status(&mut self, draft: &PartDraft) -> Result<()> {
        if self.statuses.len() >= MOST_STATUSES {
            return build_error(format!("A project has up to {MOST_STATUSES} statuses."));
        }
        let status = ProjectStatus {
            id: Uuid::new_v4(),
            name: self.read_status_name(draft, None)?,
            color: draft.color,
            status_type: StatusType::Active,
            is_fixed: false,
        };
        let last = self
            .statuses
            .iter()
            .rposition(|row| row.status_type.is_open());
        let place = last.map_or(self.statuses.len(), |place| place + 1);
        self.statuses.insert(place, status);
        Ok(())
    }

    pub fn update_status(&mut self, id: Uuid, draft: &PartDraft) -> Result<()> {
        let name = self.read_status_name(draft, Some(id))?;
        let mut rows = self.statuses.iter_mut();
        let found = rows.find(|status| status.id == id);
        let status = found.ok_or_else(|| build_missing("status", id))?;
        status.name = name;
        status.color = draft.color;
        Ok(())
    }

    pub fn move_status(&mut self, id: Uuid, place: usize) -> Result<()> {
        let found = self.statuses.iter().position(|status| status.id == id);
        let old = found.ok_or_else(|| build_missing("status", id))?;
        let status = self.statuses.remove(old);
        self.statuses.insert(place.min(self.statuses.len()), status);
        Ok(())
    }

    pub fn remove_status(&mut self, id: Uuid, to: Option<Uuid>) -> Result<()> {
        let status = self.find_status(id);
        let status = status.ok_or_else(|| build_missing("status", id))?;
        if status.is_fixed {
            return build_error(FIXED_STATUS.to_string());
        }
        if let Some(to) = to.filter(|to| *to == id || self.find_status(*to).is_none()) {
            return Err(build_missing("status", to));
        }
        self.statuses.retain(|status| status.id != id);
        Ok(())
    }

    pub fn add_label(&mut self, draft: &PartDraft) -> Result<Uuid> {
        if self.labels.len() >= MOST_LABELS {
            return build_error(format!("A project has up to {MOST_LABELS} labels."));
        }
        let label = ProjectLabel {
            id: Uuid::new_v4(),
            name: self.read_label_name(draft, None)?,
            color: draft.color,
        };
        let id = label.id;
        self.labels.push(label);
        Ok(id)
    }

    pub fn update_label(&mut self, id: Uuid, draft: &PartDraft) -> Result<()> {
        let name = self.read_label_name(draft, Some(id))?;
        let found = self.labels.iter_mut().find(|label| label.id == id);
        let label = found.ok_or_else(|| build_missing("label", id))?;
        label.name = name;
        label.color = draft.color;
        Ok(())
    }

    pub fn remove_label(&mut self, id: Uuid) {
        self.labels.retain(|label| label.id != id);
    }
}

#[cfg(test)]
#[path = "project_parts_tests.rs"]
mod tests;
