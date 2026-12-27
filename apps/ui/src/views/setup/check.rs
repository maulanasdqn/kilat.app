use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::SetupStep;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::country_sheet::ShowCountrySheet;
use crate::views::market::use_market;
use crate::views::market::Market;
use crate::views::setup::brand_facts::ShowBrandFacts;
use crate::views::setup::brand_facts::ShowNameFact;
use crate::views::setup::brand_facts::ShowSiteFacts;
use crate::views::setup::check_lines::CheckLine;
use crate::views::setup::draft_save::use_draft_save;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::draft_save::SaveState;
use crate::views::setup::search_watch::use_search_watch;
use crate::views::setup::search_watch::SearchWatch;
use crate::views::setup::search_watch::ShowSearchLine;
use crate::views::setup::setup_words::find_missing_field;
use crate::views::setup::setup_words::BrandField;
use crate::views::setup::state::use_setup;

const RENDER_MILLIS: u32 = 60;

#[derive(Clone, Copy, PartialEq)]
pub struct CheckState {
    pub open: Signal<Option<CheckLine>>,
    pub is_country_open: Signal<bool>,
    pub missing: Signal<Option<BrandField>>,
}

impl CheckState {
    pub fn find_problem(&self, field: BrandField) -> Option<BrandField> {
        (self.missing)().filter(|found| *found == field)
    }

    fn show_problem(mut self, field: BrandField) {
        self.missing.set(Some(field));
        let Some(line) = field.line() else {
            self.is_country_open.set(true);
            return;
        };
        self.open.set(Some(line));
        spawn(async move {
            wait_for_millis(RENDER_MILLIS).await;
            move_to_field(field.id());
        });
    }
}

fn use_check_state(details: &BrandDetails) -> CheckState {
    let open = if details.is_service {
        CheckLine::Words
    } else {
        CheckLine::Sell
    };
    let has_types = !details.product_types.is_empty();
    CheckState {
        open: use_signal(|| (!has_types).then_some(open)),
        is_country_open: use_signal(|| false),
        missing: use_signal(|| None),
    }
}

fn find_missing_country(market: Market) -> Option<BrandField> {
    let is_missing = market.list_chosen().is_empty();
    is_missing.then_some(BrandField::Country)
}

#[component]
fn ShowCheckActions(attempt: Attempt, save: DraftSave) -> Element {
    let state = (save.state)();
    rsx! {
        ShowMainPart {
            ShowProblemBox { attempt }
            if state != SaveState::Saved {
                p { class: "text-center text-sm text-muted-foreground", role: "status", "{state.text()}" }
            }
            ShowSubmitButton { label: "Yes, this is my brand", is_running: attempt.is_running() }
        }
    }
}

#[component]
fn ShowCountryStep(mut check: CheckState, mut save: DraftSave, watch: SearchWatch) -> Element {
    let mut close_sheet = move |()| check.is_country_open.set(false);
    rsx! {
        if (check.is_country_open)() {
            ShowCountrySheet {
                on_close: close_sheet,
                on_save: move |brand: Brand| {
                    close_sheet(());
                    check.missing.set(None);
                    save.draft.write().language = brand.details.language;
                    spawn(watch.refresh());
                }
            }
        }
    }
}

#[component]
pub fn ShowCheckPage(brand: Brand) -> Element {
    let mut setup = use_setup();
    let attempt = use_attempt();
    let market = use_market();
    let watch = use_search_watch();
    let is_known = brand.details.step == SetupStep::Done;
    let check = use_check_state(&brand.details);
    let save = use_draft_save(brand.details);
    let finish = move |event: FormEvent| {
        event.prevent_default();
        let missing = find_missing_field(&save.draft.peek());
        if let Some(field) = missing.or_else(|| find_missing_country(market)) {
            check.show_problem(field);
            return;
        }
        attempt.start(async move {
            let draft = save.stop().await;
            setup.save_step(SetupStep::Rivals, draft).await?;
            Ok(())
        });
    };
    rsx! {
        form { onsubmit: finish, novalidate: true,
            ShowAccountFrame {
                title: "Is this your brand?",
                detail: "Tap a line to change it",
                on_back: move |()| setup.step.set(SetupStep::Start),
                has_bar: true,
                actions: rsx! { ShowCheckActions { attempt, save } },
                div { class: "flex flex-col",
                    ShowNameFact { save, check }
                    ShowBrandFacts { save, check, is_known }
                    ShowSiteFacts { save }
                }
                ShowSearchLine { watch, start: "We already look for ads about" }
            }
        }
        ShowCountryStep { check, save, watch }
    }
}
