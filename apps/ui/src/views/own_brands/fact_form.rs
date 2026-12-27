use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::client::update_json;
use crate::ui::icon::IconName;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::Attempt;
use crate::views::market::BRAND_PATH;
use crate::views::own_brands::brand_page::move_focus;
use crate::views::own_brands::brand_page::SAVED;
use crate::views::own_brands::fact_proof::build_proof_id;
use crate::views::own_brands::fact_words::FactKey;
use crate::views::own_brands::fact_words::MOST_FACTS;
use crate::views::setup::draft_save::DraftSave;

pub const ADD: &str = "add-fact";
pub const NEW: &str = "new-fact";
const FIRST_PROOF: &str = "proof-0";

#[derive(Clone, Copy, PartialEq)]
pub struct FactForm {
    pub save: DraftSave,
    pub saved: Signal<BrandDetails>,
    pub open_facts: Signal<Vec<String>>,
    pub open: Signal<Option<usize>>,
    pub bad: Signal<Option<usize>>,
    pub attempt: Attempt,
    pub toasts: Toasts,
}

impl FactForm {
    pub fn add_new(mut self) {
        self.save.update(|draft| draft.facts.remove_empty());
        let count = self.save.draft.peek().facts.others.len();
        self.open.set((count < MOST_FACTS).then_some(count));
        move_focus(NEW);
    }

    pub fn write_new(self, (place, text): (usize, String)) {
        self.save.update(|draft| {
            let others = &mut draft.facts.others;
            others.resize(others.len().max(place + 1), String::new());
            others[place] = text;
        });
    }

    pub fn remove(mut self, place: usize) {
        self.save
            .update(|draft| draft.facts.remove(FactKey::Other(place)));
        let open = *self.open.peek();
        self.open.set(open.map(|open| open.saturating_sub(1)));
        move_focus(ADD);
    }

    pub fn send(mut self) {
        self.open.set(None);
        self.save.update(|draft| draft.facts.remove_empty());
        let draft = self.save.draft.peek().clone();
        let bad = draft.facts.find_bad_link(&self.open_facts.peek());
        self.bad.set(bad);
        if let Some(place) = bad {
            self.attempt.close_problem();
            move_focus(build_proof_id(place));
            return;
        }
        self.attempt.start(async move {
            let brand = update_json::<_, Brand>(BRAND_PATH, &draft).await?;
            self.save.draft.set(brand.details.clone());
            self.saved.set(brand.details);
            let has_open = !brand.open_facts.is_empty();
            self.open_facts.set(brand.open_facts);
            if has_open {
                move_focus(FIRST_PROOF);
            } else {
                self.toasts.show(IconName::CircleCheck, SAVED);
            }
            Ok(())
        });
    }
}
