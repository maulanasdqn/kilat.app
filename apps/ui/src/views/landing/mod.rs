mod example;
mod facts;
mod landing_words;
mod legal;
mod price;
mod price_words;
mod section;
mod shop_address;
mod shop_form;

use dioxus::prelude::*;

pub use example::ShowExamplePair;
pub use landing_words::find_landing_words;
pub use legal::ShowLegalLinks;
pub use legal::ShowPrivacy;
pub use legal::ShowTerms;
pub use shop_address::read_shop_address;
pub use shop_address::ShopAddress;

use crate::api::public_settings::use_public_settings;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::example::ShowExampleSteps;
use crate::views::landing::facts::ShowFacts;
use crate::views::landing::landing_words::LandingWords;
use crate::views::landing::price::ShowPrices;
use crate::views::landing::price::ShowQuestions;
use crate::views::landing::price::PRICE_ID;
use crate::views::landing::price_words::format_trial_line;
use crate::views::landing::shop_form::ShowShopForm;

const TOP_LINK: &str =
    "min-h-11 items-center px-2 text-base font-semibold text-foreground hover:underline";
pub const CLOSED_TITLE: &str = "New accounts open soon";
pub const CLOSED_DETAIL: &str = "You have an account? Log in as before.";

#[component]
pub fn ShowLanding() -> Element {
    let settings = use_public_settings();
    let is_writer_open = settings.is_writer_open;
    let words = find_landing_words(is_writer_open);
    let plans = settings.plans;
    let line = format_trial_line(plans.as_ref());
    rsx! {
        document::Title { "{words.title} | kilat" }
        div { class: "mx-auto flex w-full max-w-6xl flex-col gap-16 px-5 pb-10 pt-3 lg:gap-24 lg:px-8 lg:pt-6",
            div { class: "flex flex-col gap-8 lg:gap-16",
                ShowTopBar { has_prices: plans.is_some() }
                main { class: "flex flex-col gap-16 lg:gap-24",
                    div { class: "grid items-center gap-16 lg:grid-cols-2",
                        ShowHero { words, line, is_open: settings.is_sign_up_open }
                        div { class: "hidden lg:block", ShowExamplePair { is_writer_open } }
                    }
                    ShowExampleSteps { is_writer_open }
                    if let Some(plans) = plans.clone() {
                        ShowPrices { plans }
                    }
                    ShowQuestions { plans, is_writer_open }
                    ShowFacts { words }
                    if settings.is_sign_up_open {
                        Link { to: Route::SignUp { shop: String::new() }, class: "flex h-14 w-full items-center justify-center rounded-lg bg-bolt text-[1.0625rem] font-bold text-neutral-900 hover:bg-bolt/85 lg:hidden", "Show me ads in my market" }
                    }
                }
                footer { ShowLegalLinks {} }
            }
        }
    }
}

#[component]
fn ShowTopBar(has_prices: bool) -> Element {
    rsx! {
        header { class: "flex items-center justify-between",
            div { class: "flex items-center gap-2 text-lg font-bold text-foreground",
                ShowIcon { name: IconName::Zap, class: "size-6 fill-current text-brand" }
                "kilat"
            }
            nav { aria_label: "Main", class: "flex items-center gap-6",
                if has_prices {
                    a { href: "#{PRICE_ID}", class: "{TOP_LINK} hidden lg:inline-flex", "Price" }
                }
                Link { to: Route::LogIn {}, class: "{TOP_LINK} inline-flex", "Log in" }
            }
        }
    }
}

#[component]
fn ShowHero(words: LandingWords, line: String, is_open: bool) -> Element {
    rsx! {
        section { class: "flex flex-col gap-10",
            div { class: "flex flex-col gap-4",
                h1 { class: "text-balance text-[2.5rem] font-bold leading-[2.75rem] tracking-[-0.03em] text-foreground lg:text-[3.5rem] lg:leading-[3.75rem]", "{words.title}" }
                p { class: "text-lg leading-7 text-foreground/80 lg:text-xl lg:leading-8", "{words.detail}" }
            }
            if is_open {
                ShowShopForm { line }
            } else {
                div { class: "flex flex-col gap-1 rounded-lg bg-muted p-5",
                    p { class: "text-lg font-bold text-foreground", "{CLOSED_TITLE}" }
                    p { class: "text-base leading-6 text-muted-foreground", "{CLOSED_DETAIL}" }
                }
            }
        }
    }
}
