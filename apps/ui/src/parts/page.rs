use dioxus::prelude::*;

use crate::browser::load_page_again;
use crate::parts::files::load_file;
use crate::parts::files::send_part_facts;
use crate::parts::files::FileState;
use crate::parts::files::LoadTurn;
use crate::parts::loader::load_part;
use crate::parts::loader::show_page;
use crate::parts::Part;
use crate::route::Route;
use crate::views::load_state::ShowLoadingRows;

#[component]
pub fn ShowPart(part: Part, route: Route) -> Element {
    use_hook(|| send_part_facts(part));
    let turn = use_signal(|| 0);
    let _ = turn();
    show_page((part, route), || rsx! { ShowPartWait { part, turn } })
}

#[component]
fn ShowPartWait(part: Part, turn: Signal<u32>) -> Element {
    let mut is_silent = use_signal(|| false);
    let mut load = use_future(move || async move {
        is_silent.set(false);
        match load_file(part, LoadTurn::Wanted).await {
            FileState::Here => {
                load_part(part).await;
                turn += 1;
            }
            FileState::Old => load_page_again().await,
            FileState::Silent => is_silent.set(true),
        }
    });
    if !is_silent() {
        return rsx! { ShowLoadingRows {} };
    }
    rsx! {
        div { role: "alert", class: "space-y-4 py-10 text-center",
            p { class: "text-base text-foreground", "This page did not arrive. Check your connection." }
            button {
                r#type: "button",
                class: "min-h-11 px-4 text-base font-semibold text-foreground underline",
                onclick: move |_| load.restart(),
                "Try again"
            }
        }
    }
}
