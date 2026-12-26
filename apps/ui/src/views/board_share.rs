use dioxus::prelude::*;

use crate::api::client::load_page_origin;
use crate::api::client::ApiError;
use crate::api::folder_calls::set_share;
use crate::api::folder_types::Folder;
use crate::browser::copy_to_clipboard;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::board_words::build_share_link;
use crate::views::load_state::ShowErrorText;
use crate::views::saved_items::use_saved_items;

const WIDE: &str =
    "h-13 w-full cursor-pointer rounded-lg text-base font-semibold disabled:opacity-60";

#[component]
pub fn ShowShareSheet(folder: Folder, on_close: EventHandler<()>) -> Element {
    rsx! {
        ShowSheet { label: "Share this board", on_close,
            ShowSheetHead { title: "Share this board", on_close }
            p { class: "text-base leading-6 text-muted-foreground", "People with the link see the ideas and your notes on this board. They can like an idea or write a comment. They do not need an account." }
            ShowShareControls { folder }
        }
    }
}

#[component]
fn ShowShareControls(folder: Folder) -> Element {
    let saved = use_saved_items();
    let mut token = use_signal(|| folder.share_token.clone());
    let mut is_busy = use_signal(|| false);
    let mut problem = use_signal(|| Option::<ApiError>::None);
    let id = use_signal(|| folder.id.clone());
    let mut set_link = move |is_open: bool| {
        let id = id();
        is_busy.set(true);
        problem.set(None);
        spawn(async move {
            match set_share(&id, is_open).await {
                Ok(changed) => {
                    token.set(changed.share_token);
                    saved.refresh().await;
                }
                Err(error) => problem.set(Some(error)),
            }
            is_busy.set(false);
        });
    };
    rsx! {
        if let Some(error) = problem() {
            ShowErrorText { error, can_load: false }
        }
        if let Some(token) = token() {
            ShowShareLink { token }
            button { r#type: "button", class: "{WIDE} border border-foreground/40 text-foreground hover:bg-muted", disabled: is_busy(), onclick: move |_| set_link(false), "Turn the link off" }
            p { class: "text-sm leading-5 text-muted-foreground", "When you turn the link off, it shows nothing. A new link has a new address." }
        } else {
            button { r#type: "button", class: "{WIDE} bg-primary text-primary-foreground hover:bg-primary/85", disabled: is_busy(), onclick: move |_| set_link(true), "Create a link" }
        }
    }
}

#[component]
fn ShowShareLink(token: String) -> Element {
    let mut is_copied = use_signal(|| false);
    let origin = use_resource(load_page_origin);
    let link = build_share_link(origin().as_deref().unwrap_or_default(), &token);
    let copied = link.clone();
    rsx! {
        input { class: "h-12 w-full rounded-lg border border-foreground/40 bg-card px-4 text-base text-foreground outline-none", aria_label: "The link", readonly: true, value: "{link}" }
        button { r#type: "button", class: "{WIDE} bg-primary text-primary-foreground hover:bg-primary/85", onclick: move |_| { copy_to_clipboard(&copied); is_copied.set(true); }, if is_copied() { "Copied" } else { "Copy the link" } }
    }
}
