use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::folder_calls::create_folder;
use crate::api::folder_calls::save_bookmark;
use crate::api::folder_types::BookmarkDraft;
use crate::api::folder_types::Folder;
use crate::api::session::use_api;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::load_state::ShowErrorText;
use crate::views::save_menu::SaveTarget;

#[derive(Clone, Copy)]
struct SaveContext {
    toasts: Toasts,
    target: Signal<Option<BookmarkDraft>>,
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
        context.target.set(None);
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

#[component]
pub fn ShowSaveSheet() -> Element {
    let SaveTarget(mut target) = use_context::<SaveTarget>();
    let Some(draft) = target() else {
        return rsx! {};
    };
    rsx! {
        div { class: "fixed inset-0 z-50 m-0 flex items-end justify-center bg-black/60 sm:items-center", onclick: move |_| target.set(None),
            div { class: "flex max-h-[80dvh] w-full flex-col gap-3 rounded-t-2xl bg-background px-5 pb-6 pt-4 sm:max-w-md sm:rounded-2xl sm:border sm:border-border", role: "dialog", aria_label: "Save to a folder", aria_modal: true,
                onclick: move |event| event.stop_propagation(),
                div { class: "flex items-center justify-between gap-3",
                    div { class: "min-w-0",
                        h2 { class: "text-xl font-bold text-foreground", "Save to a folder" }
                        p { class: "truncate text-sm text-muted-foreground", "{draft.title}" }
                    }
                    button { class: "grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Close", onclick: move |_| target.set(None), ShowIcon { name: IconName::X } }
                }
                ShowFolderChoices { draft: draft.clone(), target }
                ShowNewFolder { draft, target }
            }
        }
    }
}

#[component]
fn ShowFolderChoices(draft: BookmarkDraft, target: Signal<Option<BookmarkDraft>>) -> Element {
    let context = SaveContext {
        toasts: use_toasts(),
        target,
    };
    let folders = use_api(|| async move { fetch_json::<Vec<Folder>>("/folders").await });
    rsx! {
        match &*folders.read() {
            None => rsx! { p { class: "py-4 text-base text-muted-foreground", "Loading the folders" } },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(rows)) => rsx! {
                div { class: "min-h-0 divide-y divide-border overflow-y-auto",
                    for folder in rows.clone() {
                        button { key: "{folder.id}", class: "flex min-h-14 w-full cursor-pointer items-center gap-3 py-2 text-left text-base text-foreground hover:bg-muted",
                            onclick: { let draft = draft.clone(); let folder = folder.clone(); move |_| start_saving(context, folder.clone(), draft.clone()) },
                            ShowIcon { name: IconName::Folder, class: "size-5 shrink-0 text-muted-foreground" }
                            span { class: "min-w-0 flex-1 break-words", "{folder.name}" }
                            span { class: "text-sm text-muted-foreground", "{folder.bookmark_count}" }
                        }
                    }
                }
            },
        }
    }
}

#[component]
fn ShowNewFolder(draft: BookmarkDraft, target: Signal<Option<BookmarkDraft>>) -> Element {
    let context = SaveContext {
        toasts: use_toasts(),
        target,
    };
    let mut name = use_signal(String::new);
    rsx! {
        form { class: "flex gap-2",
            onsubmit: move |event| { event.prevent_default(); start_new_folder(context, &name(), draft.clone()); },
            input { class: "h-12 min-w-0 flex-1 rounded-lg border border-foreground/40 bg-card px-4 text-base text-foreground outline-none placeholder:text-muted-foreground focus:border-primary", aria_label: "New folder", placeholder: "New folder", value: "{name}", oninput: move |event| name.set(event.value()) }
            button { class: "h-12 shrink-0 cursor-pointer rounded-lg bg-primary px-5 text-base font-semibold text-primary-foreground hover:bg-primary/85", r#type: "submit", "Create" }
        }
    }
}
