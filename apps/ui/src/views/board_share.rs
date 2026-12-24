use dioxus::prelude::*;

use crate::api::client::load_page_origin;
use crate::api::client::ApiError;
use crate::api::folder_calls::set_share;
use crate::api::folder_types::Folder;
use crate::browser::copy_to_clipboard;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::board_words::build_share_link;
use crate::views::load_state::ShowErrorText;
use crate::views::saved_items::use_saved_items;

const WIDE: &str =
    "h-[52px] w-full cursor-pointer rounded-lg text-base font-semibold disabled:opacity-60";

#[component]
pub fn ShowShareSheet(folder: Folder, on_close: EventHandler<()>) -> Element {
    rsx! {
        div { class: "fixed inset-0 z-50 m-0 flex items-end justify-center bg-black/60 sm:items-center", onclick: move |_| on_close.call(()),
            div { class: "flex max-h-[90dvh] w-full flex-col gap-4 overflow-y-auto rounded-t-2xl bg-background px-5 pb-6 pt-4 sm:max-w-md sm:rounded-2xl sm:border sm:border-border", role: "dialog", aria_label: "Share this board", aria_modal: true,
                onclick: move |event| event.stop_propagation(),
                div { class: "flex items-center justify-between gap-3",
                    h2 { class: "text-xl font-bold text-foreground", "Share this board" }
                    button { r#type: "button", class: "grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Close", onclick: move |_| on_close.call(()), ShowIcon { name: IconName::X } }
                }
                p { class: "text-base leading-6 text-muted-foreground", "People with the link see the ideas and your notes on this board. They can like an idea or write a comment. They do not need an account." }
                ShowShareControls { folder }
            }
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
            ShowErrorText { error }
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
