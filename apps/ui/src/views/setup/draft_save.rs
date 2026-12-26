use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::SetupStep;
use crate::api::client::update_json;
use crate::browser::wait_for_millis;

const TYPING_PAUSE_MILLIS: u32 = 600;
const SAVE_POLL_MILLIS: u32 = 60;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SaveState {
    Saved,
    Saving,
    Failed,
}

impl SaveState {
    pub fn text(self) -> &'static str {
        match self {
            Self::Saved => "Saved as you type",
            Self::Saving => "Saving",
            Self::Failed => "Not saved. Look at your connection",
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct DraftSave {
    pub draft: Signal<BrandDetails>,
    pub state: Signal<SaveState>,
    revision: Signal<u32>,
    is_sending: Signal<bool>,
    is_manual: bool,
}

pub fn use_draft_save(details: BrandDetails) -> DraftSave {
    DraftSave {
        draft: use_signal(|| details),
        state: use_signal(|| SaveState::Saved),
        revision: use_signal(|| 0),
        is_sending: use_signal(|| false),
        is_manual: false,
    }
}

pub fn use_manual_draft(details: BrandDetails) -> DraftSave {
    DraftSave {
        is_manual: true,
        ..use_draft_save(details)
    }
}

impl DraftSave {
    pub fn update(mut self, edit: impl FnOnce(&mut BrandDetails)) {
        edit(&mut self.draft.write());
        if self.is_manual {
            return;
        }
        self.revision += 1;
        self.state.set(SaveState::Saving);
        let current = *self.revision.peek();
        spawn(async move {
            wait_for_millis(TYPING_PAUSE_MILLIS).await;
            if *self.revision.peek() == current {
                self.save(current).await;
            }
        });
    }

    async fn save(mut self, current: u32) {
        self.wait_for_save().await;
        if *self.revision.peek() != current {
            return;
        }
        self.is_sending.set(true);
        let details = BrandDetails {
            step: SetupStep::Check,
            ..self.draft.peek().clone()
        };
        let saved = update_json::<_, Brand>("/brand", &details).await;
        self.is_sending.set(false);
        if *self.revision.peek() == current {
            self.state.set(match saved {
                Ok(_) => SaveState::Saved,
                Err(_) => SaveState::Failed,
            });
        }
    }

    async fn wait_for_save(self) {
        while *self.is_sending.peek() {
            wait_for_millis(SAVE_POLL_MILLIS).await;
        }
    }

    pub async fn stop(mut self) -> BrandDetails {
        self.revision += 1;
        self.wait_for_save().await;
        self.draft.peek().clone()
    }
}
