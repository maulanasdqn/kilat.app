use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::folder_calls::create_folder;
use crate::api::folder_calls::delete_bookmark;
use crate::api::folder_calls::save_bookmark;
use crate::api::folder_types::BookmarkDraft;
use crate::api::folder_types::Folder;
use crate::api::session::use_api;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::late_state::save_state;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::load_state::ShowErrorText;
use crate::views::save_menu::SaveTarget;
use crate::views::saved_items::use_saved_items;
use crate::views::saved_items::SavedItems;

async fn update_choice(
    saved: SavedItems,
    folder_id: &str,
    draft: &BookmarkDraft,
) -> Result<(), ApiError> {
    if let Some(row) = saved.find_in(folder_id, draft) {
        delete_bookmark(folder_id, &row.id).await?;
        saved.delete(&row.id);
    } else {
        let bookmark = save_bookmark(folder_id, draft).await?;
        saved.add(bookmark.build_saved());
    }
    Ok(())
}

#[derive(Clone)]
struct BoardChoice {
    folder_id: String,
    draft: BookmarkDraft,
    saved: SavedItems,
    toasts: Toasts,
    is_busy: Signal<bool>,
}

fn start_choice(choice: BoardChoice) {
    save_state(choice.is_busy, true);
    spawn_forever(async move {
        let answer = update_choice(choice.saved, &choice.folder_id, &choice.draft).await;
        save_state(choice.is_busy, false);
        if let Err(error) = answer {
            let toasts = choice.toasts;
            toasts.show_error(&error, move || start_choice(choice.clone()));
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
            div { class: "flex max-h-[80dvh] w-full flex-col gap-3 rounded-t-2xl bg-background px-5 pb-6 pt-4 sm:max-w-md sm:rounded-2xl sm:border sm:border-border", role: "dialog", aria_label: "Your boards", aria_modal: true,
                onclick: move |event| event.stop_propagation(),
                div { class: "flex items-center justify-between gap-3",
                    div { class: "min-w-0",
                        h2 { class: "text-xl font-bold text-foreground", "Your boards" }
                        p { class: "truncate text-sm text-muted-foreground", "{draft.title}" }
                    }
                    button { r#type: "button", class: "grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Close", onclick: move |_| target.set(None), ShowIcon { name: IconName::X } }
                }
                ShowBoardChoices { draft: draft.clone() }
                ShowNewBoard { draft }
                button { r#type: "button", class: "h-[52px] shrink-0 cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", onclick: move |_| target.set(None), "Done" }
            }
        }
    }
}

#[component]
fn ShowBoardChoices(draft: BookmarkDraft) -> Element {
    let saved = use_saved_items();
    let folders = use_api(move || {
        saved.read_revision();
        async move { fetch_json::<Vec<Folder>>("/folders").await }
    });
    rsx! {
        match &*folders.read() {
            None => rsx! { p { class: "py-4 text-base text-muted-foreground", "Loading your boards" } },
            Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
            Some(Ok(rows)) => rsx! {
                div { class: "min-h-0 divide-y divide-border overflow-y-auto",
                    for folder in rows.clone() {
                        ShowBoardChoice { key: "{folder.id}", folder, draft: draft.clone() }
                    }
                }
            },
        }
    }
}

#[component]
fn ShowBoardChoice(folder: Folder, draft: BookmarkDraft) -> Element {
    let saved = use_saved_items();
    let toasts = use_toasts();
    let is_busy = use_signal(|| false);
    let is_inside = saved.find_in(&folder.id, &draft).is_some();
    let look = if is_inside {
        "border-primary bg-primary text-primary-foreground"
    } else {
        "border-foreground/40 text-transparent"
    };
    let id = folder.id.clone();
    let start = move |_| {
        if is_busy() {
            return;
        }
        start_choice(BoardChoice {
            folder_id: id.clone(),
            draft: draft.clone(),
            saved,
            toasts,
            is_busy,
        });
    };
    rsx! {
        button { r#type: "button", class: "flex min-h-14 w-full cursor-pointer items-center gap-3 py-2 text-left text-base text-foreground hover:bg-muted", role: "checkbox", aria_checked: is_inside, onclick: start,
            span { class: "grid size-6 shrink-0 place-items-center rounded-md border {look}", ShowIcon { name: IconName::Check } }
            span { class: "min-w-0 flex-1 break-words", "{folder.name}" }
            span { class: "text-sm text-muted-foreground", "{folder.bookmark_count}" }
        }
    }
}

#[component]
fn ShowNewBoard(draft: BookmarkDraft) -> Element {
    let saved = use_saved_items();
    let toasts = use_toasts();
    let mut name = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let text = name().trim().to_string();
        if text.is_empty() {
            return;
        }
        let draft = draft.clone();
        spawn(async move {
            let result = match create_folder(text).await {
                Ok(folder) => update_choice(saved, &folder.id, &draft).await,
                Err(error) => Err(error),
            };
            match result {
                Ok(()) => name.set(String::new()),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    rsx! {
        form { class: "flex gap-2", onsubmit: start,
            input { class: "h-12 min-w-0 flex-1 rounded-lg border border-foreground/40 bg-card px-4 text-base text-foreground outline-none placeholder:text-muted-foreground focus:border-primary", aria_label: "New board", placeholder: "New board", maxlength: 60, value: "{name}", oninput: move |event| name.set(event.value()) }
            button { class: "h-12 shrink-0 cursor-pointer rounded-lg border border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-muted", r#type: "submit", "Create" }
        }
    }
}
