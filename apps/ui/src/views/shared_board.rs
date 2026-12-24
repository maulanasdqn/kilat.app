use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::session::use_api;
use crate::api::shared_types::SharedBoard;
use crate::browser::load_visitor_id;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::shared_item::ShowSharedItem;

fn format_question(brand_name: &str) -> String {
    let name = brand_name.trim();
    if name.is_empty() {
        return "Which idea do you like? You do not need an account".to_string();
    }
    format!("{name} wants to know which idea you like. You do not need an account")
}

#[component]
pub fn ShowSharedBoard(token: ReadSignal<String>) -> Element {
    let visitor_id = use_resource(load_visitor_id);
    let board = use_api(move || {
        let visitor_id = visitor_id();
        let token = token();
        async move {
            let Some(visitor_id) = visitor_id else {
                return std::future::pending().await;
            };
            fetch_json::<SharedBoard>(&format!("/shared/{token}?visitor_id={visitor_id}")).await
        }
    });
    rsx! {
        document::Title { "A board on kilat" }
        main { class: "mx-auto flex w-full max-w-xl flex-col gap-6 px-5 py-6",
            p { class: "text-xl font-bold tracking-tight text-foreground", "kilat" }
            match &*board.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: "text-2xl font-bold tracking-tight text-foreground", "This link does not work any more" }
                    p { class: "text-base leading-6 text-muted-foreground", "Ask the person who sent it for a new link." }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(found)) => rsx! {
                    div { class: "flex flex-col gap-2",
                        h1 { class: "break-words text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "{found.name}" }
                        p { class: "text-base leading-6 text-muted-foreground", "{format_question(&found.brand_name)}" }
                    }
                    if found.items.is_empty() {
                        p { class: "text-base leading-6 text-foreground", "This board has no ideas now." }
                    }
                    for item in found.items.clone() {
                        ShowSharedItem { key: "{item.id}", item, token: token(), visitor_id: visitor_id().unwrap_or_default() }
                    }
                },
            }
        }
    }
}

#[cfg(test)]
#[path = "shared_board_tests.rs"]
mod tests;
