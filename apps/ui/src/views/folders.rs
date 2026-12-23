use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::folder_calls::create_folder;
use crate::api::folder_types::Folder;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::ui::card::Card;
use crate::ui::empty_state::EmptyState;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::toast::use_toasts;
use crate::views::folder_body::FolderBody;
use crate::views::load_state::ErrorText;
use crate::views::load_state::LoadingRows;

pub fn find_active_folder(folders: &[Folder], selected: Option<&str>) -> Option<Folder> {
    let chosen = selected.and_then(|id| folders.iter().find(|folder| folder.id == id));
    chosen.or_else(|| folders.first()).cloned()
}

#[component]
pub fn Folders() -> Element {
    let mut folders = use_api(|connection| async move {
        fetch_json::<Vec<Folder>>(ApiTarget::build_tenant_target(connection, "/folders")).await
    });
    let mut selected = use_signal(|| Option::<String>::None);
    rsx! {
        PageHeader { title: "Folders", description: "Shops, ads and products that you saved. Use the folder button on a card to save it." }
        match &*folders.read() {
            None => rsx! { Card { LoadingRows {} } },
            Some(Err(error)) => rsx! { Card { div { class: "p-4", ErrorText { error: error.clone() } } } },
            Some(Ok(rows)) => {
                let active = find_active_folder(rows, selected().as_deref());
                let active_id = active.as_ref().map(|folder| folder.id.clone()).unwrap_or_default();
                rsx! {
                    div { class: "grid items-start gap-4 lg:grid-cols-[260px_1fr]",
                        Card { class: "overflow-hidden",
                            NewFolderForm { on_created: move |folder: Folder| { selected.set(Some(folder.id)); folders.restart(); } }
                            for folder in rows.clone() {
                                FolderItem { key: "{folder.id}", is_active: folder.id == active_id, folder, on_select: move |id| selected.set(Some(id)) }
                            }
                        }
                        match active {
                            Some(folder) => rsx! {
                                FolderBody { key: "{folder.id}", folder, on_change: move |()| folders.restart(), on_delete: move |()| { selected.set(None); folders.restart(); } }
                            },
                            None => rsx! {
                                Card { EmptyState { icon: IconName::Folder, title: "No folders", description: "Make a folder on the left, or save a shop, an ad or a product from the Explorer." } }
                            },
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NewFolderForm(on_created: EventHandler<Folder>) -> Element {
    let session = use_session();
    let toasts = use_toasts();
    let mut name = use_signal(String::new);
    let start = move || {
        let text = name().trim().to_string();
        if text.is_empty() {
            return;
        }
        spawn(async move {
            match create_folder(session, text).await {
                Ok(folder) => {
                    name.set(String::new());
                    on_created.call(folder);
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    rsx! {
        label { class: "m-3 flex h-9 items-center gap-2 rounded-md border border-border px-3 text-sm focus-within:border-primary/50",
            Icon { name: IconName::FolderPlus, class: "size-4 text-muted-foreground" }
            input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder: "New folder", value: "{name}",
                oninput: move |event| name.set(event.value()),
                onkeydown: move |event| if event.key() == Key::Enter { start() },
            }
        }
    }
}

#[component]
fn FolderItem(folder: Folder, is_active: bool, on_select: EventHandler<String>) -> Element {
    let state = if is_active {
        "bg-muted text-foreground"
    } else {
        "text-muted-foreground hover:bg-muted/60 hover:text-foreground"
    };
    let id = folder.id.clone();
    rsx! {
        button { class: "flex w-full cursor-pointer items-center gap-2.5 border-t border-border px-4 py-2.5 text-sm transition-colors {state}",
            onclick: move |_| on_select.call(id.clone()),
            Icon { name: IconName::Folder, class: if is_active { "size-4 text-brand" } else { "size-4" } }
            span { class: "flex-1 truncate text-left", "{folder.name}" }
            span { class: "text-xs", "{folder.bookmark_count}" }
        }
    }
}

#[cfg(test)]
#[path = "folders_tests.rs"]
mod tests;
