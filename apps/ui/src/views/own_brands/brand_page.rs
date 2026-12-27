use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::Language;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::client::update_json;
use crate::api::open_edit::save_open_edit;
use crate::api::open_edit::set_open_edit;
use crate::api::session::use_api;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::use_market;
use crate::views::market::Market;
use crate::views::market::BRAND_PATH;
use crate::views::own_brands::brand_lines::ShowBrandLines;
use crate::views::own_brands::brand_page_words::find_open_problem;
use crate::views::own_brands::brand_page_words::BrandLine;
use crate::views::own_brands::language_note::find_old_language;
use crate::views::setup::draft_save::use_manual_draft;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::setup_words::BrandField;
use crate::views::setup::ShowSetupCard;

const RENDER_MILLIS: u32 = 80;
pub const SAVED: &str = "Saved. Your next posts use it";

#[derive(Clone, Copy, PartialEq)]
pub struct BrandForm {
    pub save: DraftSave,
    pub saved: Signal<BrandDetails>,
    pub open: Signal<Option<BrandLine>>,
    pub problem: Signal<Option<BrandField>>,
    pub attempt: Attempt,
    pub wanted: Signal<Option<Language>>,
    pub old_language: Signal<Option<String>>,
    pub toasts: Toasts,
    market: Market,
}

pub fn move_focus(id: impl Into<String>) {
    let id = id.into();
    spawn_forever(async move {
        wait_for_millis(RENDER_MILLIS).await;
        move_to_field(&id);
    });
}

impl BrandForm {
    fn show_line(mut self, next: Option<BrandLine>) {
        let last = *self.open.peek();
        self.problem.set(None);
        self.open.set(next);
        match (next, last) {
            (Some(line), _) => move_focus(line.field_id()),
            (None, Some(line)) => move_focus(line.id()),
            (None, None) => {}
        }
    }

    fn save_old_language(mut self, after: &BrandDetails) {
        let old = self.old_language.peek().clone();
        let found = find_old_language(old, (&self.saved.peek(), after));
        self.old_language.set(found);
    }

    pub fn set_language(mut self, brand: Brand) {
        self.save_old_language(&brand.details);
        let language = brand.details.language;
        self.save.draft.write().language.clone_from(&language);
        self.saved.write().language = language;
        self.wanted.set(brand.wanted_language);
    }

    pub fn close(mut self) {
        let saved = self.saved.peek().clone();
        self.save.draft.set(saved);
        self.attempt.close_problem();
        self.show_line(None);
    }

    pub fn save_then_show(mut self, next: Option<BrandLine>) {
        let draft = self.save.draft.peek().clone();
        if draft == *self.saved.peek() {
            self.show_line(next);
            return;
        }
        if let Some((problem, line)) = find_open_problem(&draft) {
            self.open.set(Some(line));
            self.problem.set(Some(problem));
            move_focus(problem.id());
            return;
        }
        self.attempt.start(async move {
            let brand = update_json::<_, Brand>(BRAND_PATH, &draft).await?;
            self.market.types.set(brand.details.product_types.clone());
            self.save_old_language(&brand.details);
            let has_language = brand.details.language != self.saved.peek().language;
            self.save.draft.set(brand.details.clone());
            self.saved.set(brand.details);
            self.wanted.set(brand.wanted_language);
            self.show_line(next);
            if !has_language || self.old_language.peek().is_none() {
                self.toasts.show(IconName::CircleCheck, SAVED);
            }
            Ok(())
        });
    }
}

type Drafts = (Signal<BrandDetails>, Signal<BrandDetails>);

pub fn use_leaving_save((draft, saved): Drafts, toasts: Toasts) {
    use_effect(move || {
        let is_same = *draft.read() == *saved.read();
        let can_save = !is_same && find_open_problem(&draft.read()).is_none();
        set_open_edit(can_save.then(|| draft.read().clone()));
    });
    use_drop(move || {
        spawn_forever(async move {
            if save_open_edit().await == Ok(true) {
                toasts.show(IconName::CircleCheck, SAVED);
            }
            set_open_edit(None);
        });
    });
}

fn use_brand_form(brand: Brand, first: Option<BrandLine>) -> BrandForm {
    let details = brand.details;
    let form = BrandForm {
        save: use_manual_draft(details.clone()),
        saved: use_signal(|| details),
        open: use_signal(|| first),
        problem: use_signal(|| None),
        attempt: use_attempt(),
        wanted: use_signal(|| brand.wanted_language),
        old_language: use_signal(|| None),
        toasts: use_toasts(),
        market: use_market(),
    };
    use_effect(move || {
        if let Some(line) = first {
            move_focus(line.field_id());
        }
    });
    form
}

#[component]
pub fn ShowOwnBrand(from: String) -> Element {
    let cancel = Route::CancelPlan {};
    let is_leaving = from == cancel.to_string();
    let (to, label) = if is_leaving {
        (cancel, "Cancel the plan")
    } else {
        (Route::Settings {}, "Settings")
    };
    let brand = use_api(|| fetch_json::<Brand>(BRAND_PATH));
    let found = brand.read().clone();
    let first = is_leaving.then_some(BrandLine::Voice);
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to, label }
            div { class: "flex flex-col gap-1",
                h1 { tabindex: "-1", class: "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground outline-none", "Your brand" }
                p { class: "text-base leading-6 text-foreground/85", "kilat uses this in each new post. Tap a line to change it" }
            }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(brand)) if brand.details.step != SetupStep::Done => rsx! { ShowSetupCard { step: brand.details.step, is_told: brand.details.is_told() } },
                Some(Ok(brand)) => rsx! { ShowBrandForm { brand, first } },
            }
        }
    }
}

#[component]
fn ShowBrandForm(brand: Brand, first: Option<BrandLine>) -> Element {
    let form = use_brand_form(brand, first);
    use_leaving_save((form.save.draft, form.saved), form.toasts);
    let save = move |event: FormEvent| {
        event.prevent_default();
        form.save_then_show(None);
    };
    rsx! {
        form { onsubmit: save, novalidate: true, class: "flex flex-col border-t border-border",
            ShowBrandLines { form }
        }
    }
}
