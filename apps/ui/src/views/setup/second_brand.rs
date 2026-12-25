use dioxus::prelude::*;

use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::SetupStep;
use crate::api::own_brand_calls::load_own_brands;
use crate::api::own_brand_types::BrandOffer;
use crate::api::own_brand_types::OwnBrands;
use crate::api::session::use_api;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::landing::read_shop_address;
use crate::views::landing::ShopAddress;
use crate::views::load_state::ShowSplashScreen;
use crate::views::own_brands::save_new_brand;
use crate::views::own_brands::start_brand;
use crate::views::own_brands::NewBrand;
use crate::views::own_brands::ShowBrandMark;
use crate::views::own_brands::ShowBrandOffer;
use crate::views::setup::state::use_setup;

const KEEP: &str = "min-h-12 w-full cursor-pointer rounded-lg border border-foreground/40 px-4 \
    py-2 text-base font-semibold text-foreground hover:bg-muted disabled:opacity-60";

pub fn is_new_site(brand: &BrandDetails, address: &str) -> bool {
    let old = brand.website.as_deref().map(read_shop_address);
    let new = read_shop_address(address);
    let has_new = matches!(new, ShopAddress::Website(_));
    has_new && !brand.name.is_empty() && old != Some(new)
}

pub fn is_new_name(brand: &BrandDetails, name: &str) -> bool {
    let (old, new) = (brand.name.trim(), name.trim());
    !old.is_empty() && !new.is_empty() && old.to_lowercase() != new.to_lowercase()
}

#[component]
pub fn ShowSecondBrand(
    wanted: NewBrand,
    attempt: Attempt,
    on_accept: EventHandler<()>,
    on_back: EventHandler<()>,
) -> Element {
    let answer = use_api(load_own_brands);
    let setup = use_setup();
    let details = setup.brand.read().as_ref().map(|row| row.details.clone());
    let details = details.unwrap_or_default();
    let place = match &*answer.read() {
        None => return rsx! { ShowSplashScreen {} },
        Some(Ok(page)) if page.has_place() => Some(page.clone()),
        Some(_) => None,
    };
    let shown = wanted.format_name();
    rsx! {
        if let Some(page) = place {
            ShowBrandQuestion { page, wanted, name: details.name, attempt, on_accept, on_back, ShowWantedBrand { name: shown } }
        } else {
            ShowChangeQuestion { word: wanted.get_word(), details, attempt, on_accept, on_back, ShowWantedBrand { name: shown } }
        }
    }
}

#[component]
fn ShowWantedBrand(name: String) -> Element {
    rsx! {
        div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
            ShowBrandMark { name: name.clone() }
            p { class: "min-w-0 flex-1 break-words text-lg font-bold leading-[1.5625rem] text-foreground", "{name}" }
        }
    }
}

type BrandStart = (Signal<Option<BrandOffer>>, Callback<FormEvent>);

fn use_brand_start((page, wanted): (OwnBrands, NewBrand), attempt: Attempt) -> BrandStart {
    let mut full = use_signal(|| None::<BrandOffer>);
    let offer = page.offer.filter(|_| !page.can_add);
    let add = use_callback(move |event: FormEvent| {
        event.prevent_default();
        match offer.clone() {
            Some(offer) => {
                save_new_brand(&wanted);
                full.set(Some(offer));
            }
            None => attempt.start(start_brand(wanted.clone())),
        }
    });
    (full, add)
}

#[component]
fn ShowBrandQuestion(
    page: OwnBrands,
    wanted: NewBrand,
    name: String,
    attempt: Attempt,
    on_accept: EventHandler<()>,
    on_back: EventHandler<()>,
    children: Element,
) -> Element {
    let (shown, word) = (wanted.format_name(), wanted.get_word());
    let kept = shown.clone();
    let (full, add) = use_brand_start((page, wanted), attempt);
    let is_running = attempt.is_running();
    rsx! {
        form { onsubmit: add,
            ShowAccountFrame {
                title: "Is {shown} a new brand?",
                detail: "You use kilat for {name} now",
                on_back,
                has_bar: true,
                actions: rsx! {
                    ShowQuestionActions { attempt, word, on_accept,
                        if full().is_none() {
                            ShowSubmitButton { label: "Add {shown}", is_running }
                        }
                    }
                },
                {children}
                if let Some(offer) = full() {
                    ShowBrandOffer { offer, wanted: kept }
                } else {
                    ShowKeptBrand { name }
                }
            }
        }
    }
}

#[component]
fn ShowQuestionActions(
    attempt: Attempt,
    word: &'static str,
    on_accept: EventHandler<()>,
    children: Element,
) -> Element {
    rsx! {
        ShowMainPart {
            ShowProblemBox { attempt }
            {children}
            button { r#type: "button", class: KEEP, disabled: attempt.is_running(), onclick: move |_| on_accept.call(()), "No, my brand has a new {word}" }
        }
    }
}

#[component]
fn ShowKeptBrand(name: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            p { class: "text-lg font-bold leading-[1.5625rem] text-foreground", "{name} stays as it is" }
            p { class: "text-base leading-6 text-muted-foreground", "Its posts, its competitors and its plan do not change" }
        }
    }
}

#[component]
fn ShowChangeQuestion(
    word: &'static str,
    details: BrandDetails,
    attempt: Attempt,
    on_accept: EventHandler<()>,
    on_back: EventHandler<()>,
    children: Element,
) -> Element {
    let mut setup = use_setup();
    let name = details.name.clone();
    let step = match details.step {
        SetupStep::Start => SetupStep::Check,
        step => step,
    };
    let is_running = attempt.is_running();
    rsx! {
        form { onsubmit: move |event: FormEvent| { event.prevent_default(); on_accept.call(()); },
            ShowAccountFrame {
                title: "Does {name} have a new {word}?",
                detail: "You use kilat for {name} now",
                on_back,
                has_bar: true,
                actions: rsx! {
                    ShowMainPart {
                        ShowProblemBox { attempt }
                        ShowSubmitButton { label: "My brand has a new {word}", is_running }
                        button { r#type: "button", class: KEEP, disabled: is_running, onclick: move |_| setup.step.set(step), "Keep {name}" }
                    }
                },
                {children}
                p { class: "text-base leading-6 text-muted-foreground", "One account has one brand. The posts, the competitors and the plan of {name} stay, and we read the facts of the brand again" }
            }
        }
    }
}

#[cfg(test)]
#[path = "second_brand_tests.rs"]
mod tests;
