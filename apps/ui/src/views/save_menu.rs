use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::folder_calls::create_folder;
use crate::api::folder_calls::save_bookmark;
use crate::api::folder_types::BookmarkDraft;
use crate::api::folder_types::Folder;
use crate::api::session::use_api;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::load_state::ErrorText;

#[derive(Clone, Copy)]
struct SaveContext {
    toasts: Toasts,
    is_open: Signal<bool>,
}

fn start_saving(mut context: SaveContext, folder: Folder, draft: BookmarkDraft) {
    spawn(async move {
        match save_bookmark(&folder.id, &draft).await {
            Ok(_) => context.toasts.show(
                IconName::CircleCheck,
                format!("Saved {} to {}.", draft.title, folder.name),
            ),
            Err(error) => context
                .toasts
                .show(IconName::CircleAlert, error.to_string()),
        }
        context.is_open.set(false);
    });
}

fn start_new_folder(context: SaveContext, name: &str, draft: BookmarkDraft) {
    let name = name.trim().to_string();
    if name.is_empty() {
        return;
    }
    spawn(async move {
        match create_folder(name).await {
            Ok(folder) => start_saving(context, folder, draft),
            Err(error) => context
                .toasts
                .show(IconName::CircleAlert, error.to_string()),
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SaveLook {
    #[default]
    Icon,
    Wide,
    Bar,
}

#[component]
pub fn SaveButton(draft: BookmarkDraft, #[props(default)] look: SaveLook) -> Element {
    let mut is_open = use_signal(|| false);
    let state = if is_open() {
        "border-primary/50 text-primary"
    } else {
        "border-border text-muted-foreground hover:text-primary"
    };
    rsx! {
        div { class: "relative", onclick: move |event| event.stop_propagation(),
            if look == SaveLook::Icon {
                button { class: "grid size-8 cursor-pointer place-items-center rounded-md border bg-background/80 transition-colors {state}", title: "Save to a folder",
                    onclick: move |_| is_open.toggle(),
                    Icon { name: IconName::FolderPlus, class: "size-4" }
                }
            } else {
                button { class: "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 text-base font-semibold text-foreground transition-colors hover:bg-muted",
                    aria_expanded: is_open(), onclick: move |_| is_open.toggle(), "Save"
                }
            }
            if is_open() {
                SaveMenu { draft: draft.clone(), is_open, is_above: look == SaveLook::Bar }
            }
        }
    }
}

#[component]
fn SaveMenu(draft: BookmarkDraft, is_open: Signal<bool>, is_above: bool) -> Element {
    let place = if is_above {
        "bottom-full mb-2"
    } else {
        "top-full mt-1"
    };
    let context = SaveContext {
        toasts: use_toasts(),
        is_open,
    };
    let folders = use_api(|| async move { fetch_json::<Vec<Folder>>("/folders").await });
    let mut name = use_signal(String::new);
    let new_draft = draft.clone();
    rsx! {
        div { class: "animate-in fade-in absolute right-0 {place} z-30 w-60 rounded-lg border border-border bg-card p-2 text-left shadow-lg",
            p { class: "px-2 pb-1 text-xs font-medium text-muted-foreground", "Save to a folder" }
            match &*folders.read() {
                None => rsx! { p { class: "px-2 py-1 text-xs text-muted-foreground", "Loading the folders" } },
                Some(Err(error)) => rsx! { div { class: "px-2", ErrorText { error: error.clone() } } },
                Some(Ok(rows)) => rsx! {
                    div { class: "max-h-48 overflow-y-auto",
                        for folder in rows.clone() {
                            FolderChoice { key: "{folder.id}", folder, draft: draft.clone(), is_open }
                        }
                    }
                },
            }
            label { class: "mt-1 flex h-8 items-center gap-2 rounded-md border border-border px-2 text-xs focus-within:border-primary/50",
                Icon { name: IconName::FolderPlus, class: "size-3.5 text-muted-foreground" }
                input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder: "New folder, then Enter", value: "{name}",
                    oninput: move |event| name.set(event.value()),
                    onkeydown: move |event| if event.key() == Key::Enter { start_new_folder(context, &name(), new_draft.clone()) },
                }
            }
        }
    }
}

#[component]
fn FolderChoice(folder: Folder, draft: BookmarkDraft, is_open: Signal<bool>) -> Element {
    let context = SaveContext {
        toasts: use_toasts(),
        is_open,
    };
    let label = folder.name.clone();
    let count = folder.bookmark_count;
    rsx! {
        button { class: "flex w-full cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-sm text-foreground hover:bg-muted",
            onclick: move |_| start_saving(context, folder.clone(), draft.clone()),
            Icon { name: IconName::Folder, class: "size-4 text-muted-foreground" }
            span { class: "flex-1 truncate text-left", "{label}" }
            span { class: "text-xs text-muted-foreground", "{count}" }
        }
    }
}
