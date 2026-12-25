use dioxus::prelude::*;

use crate::api::brand_types::BrandDetails;
use crate::api::brand_types::SetupStep;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::ShowAccountFrame;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::landing::read_shop_address;
use crate::views::landing::ShopAddress;
use crate::views::setup::state::use_setup;

const KEEP: &str = "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-muted disabled:opacity-60";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrandChange {
    Address,
    Name,
}

impl BrandChange {
    const fn word(self) -> &'static str {
        match self {
            Self::Address => "address",
            Self::Name => "name",
        }
    }
}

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

pub fn format_shown_site(address: &str) -> String {
    match read_shop_address(address) {
        ShopAddress::Website(host) => host,
        _ => address.trim().to_string(),
    }
}

#[component]
pub fn ShowSecondBrand(
    change: BrandChange,
    wanted: String,
    attempt: Attempt,
    on_accept: EventHandler<()>,
    on_back: EventHandler<()>,
) -> Element {
    let mut setup = use_setup();
    let details = setup.brand.read().as_ref().map(|row| row.details.clone());
    let details = details.unwrap_or_default();
    let name = details.name.clone();
    let word = change.word();
    let step = match details.step {
        SetupStep::Start => SetupStep::Check,
        step => step,
    };
    let first = wanted.chars().next().unwrap_or_default().to_uppercase();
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
                        ShowSubmitButton { label: "My brand has a new {word}", is_running: attempt.is_running() }
                        button { r#type: "button", class: KEEP, disabled: attempt.is_running(), onclick: move |_| setup.step.set(step), "Keep {name}" }
                    }
                },
                div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
                    span { class: "grid size-12 shrink-0 place-items-center rounded-lg bg-background text-xl font-bold text-foreground", aria_hidden: true, "{first}" }
                    p { class: "min-w-0 flex-1 break-words text-lg font-bold leading-[1.5625rem] text-foreground", "{wanted}" }
                }
                p { class: "text-base leading-6 text-muted-foreground", "One account has one brand. The posts, the competitors and the plan of {name} stay, and we read the facts of the brand again" }
            }
        }
    }
}

#[cfg(test)]
#[path = "second_brand_tests.rs"]
mod tests;
