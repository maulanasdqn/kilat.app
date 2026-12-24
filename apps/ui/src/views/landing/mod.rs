mod example;
mod facts;
mod landing_words;
mod shop_form;

use dioxus::prelude::*;

pub use example::ShowExamplePair;
pub use landing_words::find_landing_words;
pub use landing_words::find_shop_name;

use crate::api::public_settings::use_public_settings;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::landing::example::ShowExampleSteps;
use crate::views::landing::facts::ShowFacts;
use crate::views::landing::landing_words::LandingWords;
use crate::views::landing::shop_form::ShowShopForm;

#[component]
pub fn ShowLanding() -> Element {
    let is_writer_open = use_public_settings().is_writer_open;
    let words = find_landing_words(is_writer_open);
    rsx! {
        document::Title { "{words.title} | kilat" }
        div { class: "mx-auto flex w-full max-w-6xl flex-col gap-16 px-5 pb-10 pt-3 lg:gap-24 lg:px-8 lg:pt-6",
            div { class: "flex flex-col gap-8 lg:gap-16",
                ShowTopBar {}
                main { class: "flex flex-col gap-16 lg:gap-24",
                    div { class: "grid items-center gap-16 lg:grid-cols-2",
                        ShowHero { words }
                        div { class: "hidden lg:block", ShowExamplePair { is_writer_open } }
                    }
                    ShowExampleSteps { is_writer_open }
                    ShowFacts { words }
                    Link { to: Route::SignUp { shop: String::new() }, class: "flex h-14 w-full items-center justify-center rounded-lg bg-brand text-[1.0625rem] font-bold text-neutral-900 hover:bg-brand/85 lg:hidden", "Show me ads in my market" }
                }
            }
        }
    }
}

#[component]
fn ShowTopBar() -> Element {
    rsx! {
        header { class: "flex items-center justify-between",
            div { class: "flex items-center gap-2 text-lg font-bold text-foreground",
                ShowIcon { name: IconName::Zap, class: "size-6 fill-current text-brand" }
                "kilat"
            }
            Link { to: Route::LogIn {}, class: "inline-flex min-h-11 items-center px-2 text-base font-semibold text-foreground hover:underline", "Log in" }
        }
    }
}

#[component]
fn ShowHero(words: LandingWords) -> Element {
    rsx! {
        section { class: "flex flex-col gap-10",
            div { class: "flex flex-col gap-4",
                h1 { class: "text-balance text-[2.5rem] font-bold leading-[2.75rem] tracking-[-0.03em] text-foreground lg:text-[3.5rem] lg:leading-[3.75rem]", "{words.title}" }
                p { class: "text-lg leading-7 text-foreground/80 lg:text-xl lg:leading-8", "{words.detail}" }
            }
            ShowShopForm {}
        }
    }
}
