use dioxus::prelude::*;

use crate::api::own_brand_calls::load_own_brands;
use crate::api::own_brand_types::OwnBrands;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowTextField;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::own_brands::brand_offer::ShowBrandOffer;
use crate::views::own_brands::brand_words::format_other_brands;
use crate::views::own_brands::fact_rows::ShowWayChoice;
use crate::views::own_brands::wanted_brand::save_new_brand;
use crate::views::own_brands::wanted_brand::start_brand;
use crate::views::own_brands::wanted_brand::NewBrand;
use crate::views::own_brands::wanted_brand::WORDS;

#[component]
pub fn ShowNewBrand() -> Element {
    let answer = use_api(load_own_brands);
    let found = answer.read().clone();
    let line = format_other_brands(use_session().count_brands());
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Settings {}, label: "Back" }
            div { class: "flex flex-col gap-1",
                h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Add a brand" }
                p { class: "text-base leading-6 text-muted-foreground", "{line}" }
            }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(page)) => rsx! { ShowNewForm { page } },
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct NewWords {
    has_website: Signal<bool>,
    address: Signal<String>,
    name: Signal<String>,
    offer: Signal<String>,
    way: Signal<String>,
}

impl NewWords {
    fn build(&self) -> NewBrand {
        if *self.has_website.peek() {
            return NewBrand::Site(self.address.peek().clone());
        }
        NewBrand::Told {
            name: self.name.peek().clone(),
            offer: self.offer.peek().clone(),
            way: self.way.peek().clone(),
        }
    }
}

fn use_new_words() -> NewWords {
    let mut words = NewWords {
        has_website: use_signal(|| true),
        address: use_signal(String::new),
        name: use_signal(String::new),
        offer: use_signal(String::new),
        way: use_signal(String::new),
    };
    use_future(move || async move {
        match load_words::<NewBrand>(WORDS).await {
            Some(NewBrand::Site(old)) => words.address.set(old),
            Some(NewBrand::Told { name, offer, way }) => {
                words.has_website.set(false);
                words.name.set(name);
                words.offer.set(offer);
                words.way.set(way);
            }
            None => (),
        }
    });
    words
}

#[component]
fn ShowNewForm(page: OwnBrands) -> Element {
    let attempt = use_attempt();
    let words = use_new_words();
    let mut full = use_signal(|| None);
    let offer = page.offer.filter(|_| !page.can_add);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let (wanted, offer) = (words.build(), offer.clone());
        attempt.start(async move {
            wanted.validate()?;
            if let Some(offer) = offer {
                save_new_brand(&wanted);
                full.set(Some((offer, wanted.format_name())));
                return Ok(());
            }
            delete_words(WORDS);
            start_brand(wanted).await
        });
    };
    if let Some((offer, wanted)) = full() {
        return rsx! { ShowBrandOffer { offer, wanted } };
    }
    rsx! {
        form { class: "flex flex-col gap-6", novalidate: true, onsubmit: start,
            ShowNewFields { words }
            ShowNewActions { attempt, has_website: words.has_website }
        }
    }
}

#[component]
fn ShowNewFields(words: NewWords) -> Element {
    if (words.has_website)() {
        return rsx! {
            ShowTextField { id: "website", label: "Website or shop address", value: words.address, placeholder: "yourshop.com", input_mode: "url" }
        };
    }
    rsx! {
        ShowTextField { id: "told-name", label: "Brand name", value: words.name }
        ShowTextField { id: "told-offer", label: "What do you sell, and who buys it?", value: words.offer, placeholder: "Coffee beans for people who brew at home" }
        ShowWayChoice { way: words.way }
    }
}

#[component]
fn ShowNewActions(attempt: Attempt, has_website: Signal<bool>) -> Element {
    let is_running = attempt.is_running();
    let (label, other) = if has_website() {
        ("Read the site", "The brand has no website")
    } else {
        ("Continue", "The brand has a website")
    };
    let switch = move |_| {
        attempt.close_problem();
        has_website.toggle();
    };
    rsx! {
        ShowActionBar {
            ShowMainPart {
                ShowProblemBox { attempt }
                ShowSubmitButton { label, is_running }
            }
            button { r#type: "button", class: TEXT_LINK, disabled: is_running, onclick: switch, "{other}" }
        }
    }
}
