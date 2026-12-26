mod example;
mod facts;
mod hero;
mod landing_words;
mod launch_form;
mod launch_words;
mod legal;
mod market_strip;
mod preview;
mod price;
mod price_words;
mod section;
mod shop_address;
mod shop_form;
mod steps;
mod top_bar;

use dioxus::prelude::*;

pub use landing_words::find_landing_words;
pub use launch_form::ShowLaunchForm;
pub use launch_words::format_launch_source;
pub use launch_words::format_launch_total;
pub use legal::ShowLegalLinks;
pub use legal::ShowPrivacy;
pub use legal::ShowTerms;
pub use price_words::format_trial_line;
pub use shop_address::read_shop_address;
pub use shop_address::ShopAddress;

use crate::api::public_settings::use_public_settings;
use crate::views::landing::example::ShowExampleRow;
use crate::views::landing::facts::ShowFacts;
use crate::views::landing::hero::ShowEndBand;
use crate::views::landing::hero::ShowHero;
use crate::views::landing::market_strip::ShowMarketStrip;
use crate::views::landing::preview::ShowAppPreview;
use crate::views::landing::price::ShowPrices;
use crate::views::landing::price::ShowQuestions;
use crate::views::landing::steps::ShowSteps;
use crate::views::landing::top_bar::ShowTopBar;

pub const CLOSED_TITLE: &str = "New accounts open soon";
pub const CLOSED_DETAIL: &str = "You have an account? Log in as before.";
pub const YELLOW: &str = "bg-bolt text-[#141414]";
const PAGE_GLOW: &str = "door-glow pointer-events-none absolute left-1/2 top-0 -z-10 h-[36rem] w-[72rem] max-w-[160vw] -translate-x-1/2 -translate-y-1/3 rounded-full bg-brand/15 blur-[120px]";

#[component]
pub fn ShowLanding() -> Element {
    let settings = use_public_settings();
    let is_writer_open = settings.is_writer_open;
    let is_open = settings.is_sign_up_open;
    let words = find_landing_words(is_writer_open);
    let plans = settings.plans;
    let line = format_trial_line(plans.as_ref());
    rsx! {
        document::Title { "{words.title} | kilat" }
        div { class: "relative isolate overflow-x-clip",
            div { class: PAGE_GLOW }
            div { class: "landing-dots pointer-events-none absolute inset-x-0 top-0 -z-10 h-[48rem] text-muted-foreground/25" }
            ShowTopBar { has_prices: plans.is_some(), is_open }
            main { class: "mx-auto flex w-full max-w-6xl flex-col gap-24 px-5 pb-10 pt-6 sm:pt-10 lg:gap-32 lg:px-8 lg:pt-14",
                div { class: "flex flex-col gap-16 lg:gap-20",
                    ShowHero { words, line, is_open }
                    ShowMarketStrip {}
                    if is_writer_open {
                        ShowExampleRow {}
                    } else {
                        ShowAppPreview {}
                    }
                }
                ShowSteps { is_writer_open }
                if let Some(plans) = plans.clone() {
                    ShowPrices { plans }
                }
                ShowQuestions { plans, is_writer_open }
                ShowFacts { words }
                ShowEndBand { is_open }
                footer { ShowLegalLinks {} }
            }
        }
    }
}
