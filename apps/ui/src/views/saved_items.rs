use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::folder_types::BookmarkDraft;
use crate::api::folder_types::SavedRef;

#[derive(Clone, Copy)]
pub struct SavedItems {
    rows: Signal<Vec<SavedRef>>,
    revision: Signal<u32>,
}

impl SavedItems {
    pub fn read_revision(&self) -> u32 {
        (self.revision)()
    }

    pub fn find_in(&self, folder_id: &str, draft: &BookmarkDraft) -> Option<SavedRef> {
        let rows = self.rows.read();
        let found = rows
            .iter()
            .find(|row| row.folder_id == folder_id && is_same_item(row, draft));
        found.cloned()
    }

    pub fn is_saved(&self, draft: &BookmarkDraft) -> bool {
        self.rows.read().iter().any(|row| is_same_item(row, draft))
    }

    pub fn count_kind(&self, kind: &str) -> i64 {
        let rows = self.rows.read();
        let mut ids: Vec<&str> = rows
            .iter()
            .filter(|row| row.kind == kind)
            .map(|row| row.target_id.as_str())
            .collect();
        ids.sort_unstable();
        ids.dedup();
        i64::try_from(ids.len()).unwrap_or(i64::MAX)
    }

    pub fn add(mut self, saved: SavedRef) {
        self.delete(&saved.id);
        self.rows.write().push(saved);
    }

    pub fn delete(mut self, id: &str) {
        self.rows.write().retain(|row| row.id != id);
        self.revision += 1;
    }

    pub async fn refresh(mut self) {
        if let Ok(rows) = fetch_json::<Vec<SavedRef>>("/bookmarks").await {
            self.rows.set(rows);
        }
        self.revision += 1;
    }
}

fn is_same_item(row: &SavedRef, draft: &BookmarkDraft) -> bool {
    row.kind == draft.kind && row.target_id == draft.target_id
}

pub fn install_saved_items() -> SavedItems {
    use_context_provider(|| SavedItems {
        rows: Signal::new(Vec::new()),
        revision: Signal::new(0),
    })
}

pub fn load_saved_items() {
    let mut saved = use_saved_items();
    use_effect(move || {
        saved.rows.set(Vec::new());
        spawn(saved.refresh());
    });
}

pub fn use_saved_items() -> SavedItems {
    use_context::<SavedItems>()
}
