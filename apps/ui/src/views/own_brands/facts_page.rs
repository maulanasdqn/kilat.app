use dioxus::prelude::*;

use crate::api::brand_types::Brand;
use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::BrandFacts;
use crate::api::brand_types::SetupStep;
use crate::api::client::fetch_json;
use crate::api::client::update_json;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::market::BRAND_PATH;
use crate::views::own_brands::brand_page::move_focus;
use crate::views::own_brands::brand_page::use_leaving_save;
use crate::views::own_brands::brand_page::SAVED;
use crate::views::own_brands::fact_proof::ShowFactProof;
use crate::views::own_brands::fact_rows::ShowFactRow;
use crate::views::own_brands::fact_rows::HINT;
use crate::views::own_brands::fact_words::FactKey;
use crate::views::own_brands::fact_words::LONGEST_FACT;
use crate::views::own_brands::fact_words::LONGEST_PRICE;
use crate::views::own_brands::fact_words::LONGEST_WAY;
use crate::views::own_brands::fact_words::MOST_FACTS;
use crate::views::setup::check_fields::ShowDraftField;
use crate::views::setup::check_fields::LABEL;
use crate::views::setup::draft_save::use_manual_draft;
use crate::views::setup::draft_save::DraftSave;
use crate::views::setup::ShowSetupCard;

const ADD: &str = "add-fact";
const NEW: &str = "new-fact";
const FIRST_PROOF: &str = "proof-0";
const OUTLINE: &str = "min-h-12 w-full cursor-pointer rounded-lg border border-foreground/40 px-4 \
    text-base font-semibold text-foreground hover:bg-muted";

#[derive(Clone, Copy, PartialEq)]
struct FactForm {
    save: DraftSave,
    saved: Signal<BrandDetails>,
    open_facts: Signal<Vec<String>>,
    open: Signal<Option<usize>>,
    attempt: Attempt,
    toasts: Toasts,
}

impl FactForm {
    fn add_new(mut self) {
        self.save.update(|draft| draft.facts.remove_empty());
        let count = self.save.draft.peek().facts.others.len();
        self.open.set((count < MOST_FACTS).then_some(count));
        move_focus(NEW);
    }

    fn write_new(self, (place, text): (usize, String)) {
        self.save.update(|draft| {
            let others = &mut draft.facts.others;
            others.resize(others.len().max(place + 1), String::new());
            others[place] = text;
        });
    }

    fn remove(mut self, place: usize) {
        self.save
            .update(|draft| draft.facts.remove(FactKey::Other(place)));
        let open = *self.open.peek();
        self.open.set(open.map(|open| open.saturating_sub(1)));
        move_focus(ADD);
    }

    fn send(mut self) {
        self.open.set(None);
        self.save.update(|draft| draft.facts.remove_empty());
        let draft = self.save.draft.peek().clone();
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

#[component]
pub fn ShowFacts(post: String) -> Element {
    let brand = use_api(|| fetch_json::<Brand>(BRAND_PATH));
    let found = brand.read().clone();
    let (to, label) = if post.is_empty() {
        let from = String::new();
        (Route::OwnBrand { from }, "Your brand")
    } else {
        (Route::PostPage { id: post }, "Your post")
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to, label }
            div { class: "flex flex-col gap-1",
                h1 { tabindex: "-1", class: "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground outline-none", "Facts for your posts" }
                p { class: "text-base leading-6 text-foreground/85", "kilat writes only what is true. Each fact gives your posts something new to say" }
            }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(brand)) if brand.details.step != SetupStep::Done => rsx! { ShowSetupCard { step: brand.details.step, is_told: brand.details.is_told() } },
                Some(Ok(brand)) => rsx! { ShowFactForm { brand } },
            }
        }
    }
}

#[component]
fn ShowFactForm(brand: Brand) -> Element {
    let details = brand.details;
    let form = FactForm {
        save: use_manual_draft(details.clone()),
        saved: use_signal(|| details),
        open_facts: use_signal(|| brand.open_facts),
        open: use_signal(|| None),
        attempt: use_attempt(),
        toasts: use_toasts(),
    };
    use_leaving_save((form.save.draft, form.saved), form.toasts);
    let facts = (form.save.draft)().facts;
    let send = move |event: FormEvent| {
        event.prevent_default();
        form.send();
    };
    rsx! {
        form { onsubmit: send, novalidate: true, class: "flex flex-col gap-6",
            ShowFirstFacts { form, facts: facts.clone() }
            ShowOtherFacts { form, others: facts.others }
            ShowActionBar {
                ShowMainPart {
                    ShowProblemBox { attempt: form.attempt }
                    ShowSubmitButton { label: "Save", is_running: form.attempt.is_running() }
                }
            }
        }
    }
}

#[component]
fn ShowFirstFacts(form: FactForm, facts: BrandFacts) -> Element {
    let save = form.save;
    let open_facts = (form.open_facts)();
    rsx! {
        div { class: "flex flex-col gap-2",
            ShowDraftField { id: "way-to-buy", label: "How people buy", value: facts.way_to_buy.clone(), placeholder: "Message us on Instagram", max: Some(LONGEST_WAY),
                on_change: move |text| save.update(|draft| draft.facts.way_to_buy = text)
            }
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{HINT}" }
            ShowFactProof { fact: facts.way_to_buy, open_facts: open_facts.clone(), save }
        }
        div { class: "flex flex-col gap-2",
            ShowDraftField { id: "fact-price", label: "Price", value: facts.price.clone(), placeholder: "Knife sharpening from $8", max: Some(LONGEST_PRICE),
                on_change: move |text| save.update(|draft| draft.facts.price = text)
            }
            ShowFactProof { fact: facts.price, open_facts, save }
        }
    }
}

#[component]
fn ShowOtherFacts(form: FactForm, others: Vec<String>) -> Element {
    let is_full = others.len() >= MOST_FACTS;
    let open = (form.open)();
    let text = open.and_then(|place| others.get(place).cloned());
    let rows = others.into_iter().enumerate();
    let rows: Vec<_> = rows.filter(|(place, _)| Some(*place) != open).collect();
    rsx! {
        section { class: "flex flex-col gap-3", aria_label: "What else is true",
            h2 { class: LABEL, "What else is true" }
            if !rows.is_empty() {
                ul { class: "flex flex-col border-t border-border",
                    for (place, fact) in rows {
                        ShowFactRow { key: "{fact}", fact: fact.clone(), on_remove: move |()| form.remove(place),
                            ShowFactProof { fact, open_facts: (form.open_facts)(), save: form.save }
                        }
                    }
                }
            }
            if let Some(place) = open {
                ShowDraftField { id: NEW, label: "One more fact", value: text.unwrap_or_default(), placeholder: "Most tools are ready in two days", max: Some(LONGEST_FACT),
                    on_change: move |text| form.write_new((place, text))
                }
            }
            if is_full {
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "You have 10 facts. Remove one to add another" }
            } else {
                button { r#type: "button", id: ADD, class: OUTLINE, onclick: move |_| form.add_new(), "Add a fact" }
            }
        }
    }
}
