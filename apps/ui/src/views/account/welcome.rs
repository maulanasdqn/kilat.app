use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::account::frame::AccountFrame;
use crate::views::account::frame::TEXT_LINK;

const TILE: &str =
    "motion-press flex min-h-16 cursor-pointer items-center rounded-lg bg-muted px-4 \
    py-3 text-left text-base font-semibold text-foreground hover:bg-secondary";
const TILE_COUNT: usize = 6;

#[component]
pub fn Welcome() -> Element {
    let niches = use_api(|| fetch_json::<Vec<String>>("/niches"));
    rsx! {
        AccountFrame {
            title: "What do you sell?",
            detail: "Tap one, and we show you ads and products for it.",
            actions: rsx! { Link { to: Route::Dashboard {}, class: TEXT_LINK, "I sell something else" } },
            div { class: "grid grid-cols-2 gap-3",
                match &*niches.read() {
                    None => rsx! {
                        for tile in 0..TILE_COUNT {
                            div { key: "{tile}", class: "skeleton min-h-16 rounded-lg" }
                        }
                    },
                    Some(Ok(names)) => rsx! {
                        for name in names.iter().cloned() {
                            Link { key: "{name}", to: Route::Niche { name: name.clone() }, class: TILE, "{name}" }
                        }
                    },
                    Some(Err(_)) => rsx! {},
                }
            }
            ConfirmLater {}
        }
    }
}

#[component]
fn ConfirmLater() -> Element {
    let waiting = use_session().person().filter(|person| !person.is_confirmed);
    let Some(person) = waiting else {
        return rsx! {};
    };
    rsx! {
        div { class: "rounded-lg border border-border p-4",
            p { class: "font-semibold text-foreground", "Confirm your email later" }
            p { class: "mt-1 text-sm leading-relaxed text-muted-foreground",
                "We sent a link to {person.email}. You need it to follow a shop."
            }
        }
    }
}
