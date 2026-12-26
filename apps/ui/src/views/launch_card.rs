use dioxus::prelude::*;

use crate::api::launch_calls::load_launch_sources;
use crate::api::session::use_api;
use crate::ui::card::ShowCard;
use crate::views::landing::format_launch_source;
use crate::views::landing::format_launch_total;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingCard;

#[component]
pub fn ShowLaunchCard() -> Element {
    let sources = use_api(load_launch_sources);
    let answer = sources.read();
    match &*answer {
        None => rsx! { ShowLoadingCard {} },
        Some(Err(error)) => rsx! { ShowErrorCard { error: error.clone() } },
        Some(Ok(rows)) => rsx! {
            ShowCard { class: "space-y-2 p-4",
                h2 { class: "text-base font-semibold text-foreground", "{format_launch_total(rows)}" }
                p { class: "text-sm text-muted-foreground", "They get one email when sign-up opens" }
                ul { class: "text-sm text-foreground",
                    for row in rows.clone() {
                        li { "{format_launch_source(&row)}" }
                    }
                }
            }
        },
    }
}
