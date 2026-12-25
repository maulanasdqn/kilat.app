use dioxus::prelude::*;

use crate::api::answer::ApiError;
use crate::api::client::fetch_json;
use crate::api::early::use_early_start;
use crate::api::session::use_api;
use crate::api::shared_types::SharedBoard;
use crate::browser::load_visitor_id;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::shared_item::ShowSharedItem;

pub fn build_board_path(token: &str) -> String {
    format!("/shared/{token}")
}

fn format_question(brand_name: &str) -> String {
    let name = brand_name.trim();
    if name.is_empty() {
        return "Which idea do you like? You do not need an account".to_string();
    }
    format!("{name} wants to know which idea you like. You do not need an account")
}

async fn load_board(token: String, visitor_id: Option<String>) -> Result<SharedBoard, ApiError> {
    let Some(visitor_id) = visitor_id else {
        return std::future::pending().await;
    };
    let path = build_board_path(&token);
    fetch_json(&format!("{path}?visitor_id={visitor_id}")).await
}

#[component]
pub fn ShowSharedBoard(token: ReadSignal<String>) -> Element {
    let visitor_id = use_resource(load_visitor_id);
    let board = use_api(move || load_board(token(), visitor_id()));
    use_early_start(board, move || Some(build_board_path(&token.peek())));
    let visitor = visitor_id().unwrap_or_default();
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
                        ShowSharedItem { key: "{item.id}{visitor}{item.is_liked}", item, token: token(), visitor_id: visitor.clone() }
                    }
                },
            }
        }
    }
}

#[cfg(test)]
#[path = "shared_board_tests.rs"]
mod tests;
