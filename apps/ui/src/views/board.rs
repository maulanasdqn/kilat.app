use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::client::fetch_json;
use crate::api::folder_calls::delete_folder;
use crate::api::folder_calls::restore_folder;
use crate::api::folder_types::Board;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::board_item::ShowBoardItem;
use crate::views::board_share::ShowShareSheet;
use crate::views::board_words::format_board_line;
use crate::views::folders::ShowAddLink;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::saved_items::use_saved_items;
use crate::views::saved_items::SavedItems;

const TEXT_BUTTON: &str =
    "h-11 cursor-pointer text-base font-semibold text-foreground hover:underline";

#[component]
pub fn ShowBoard(id: ReadSignal<String>) -> Element {
    let saved = use_saved_items();
    let board = use_api(move || {
        saved.read_revision();
        let path = format!("/folders/{id}");
        async move { fetch_json::<Board>(&path).await }
    });
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-5",
            match &*board.read() {
                None => rsx! {
                    ShowBackLink { to: Route::Folders {}, label: "Saved" }
                    ShowLoadingRows {}
                },
                Some(Err(error)) if error.is_missing() => rsx! {
                    ShowBackLink { to: Route::Folders {}, label: "Saved" }
                    h1 { class: "text-2xl font-bold tracking-tight text-foreground", "You do not have this board" }
                    p { class: "text-muted-foreground", "The address can be wrong, or you deleted the board. Go back to see all your boards." }
                },
                Some(Err(error)) => rsx! {
                    ShowBackLink { to: Route::Folders {}, label: "Saved" }
                    ShowErrorText { error: error.clone() }
                },
                Some(Ok(found)) => rsx! { ShowBoardBody { board: found.clone() } },
            }
        }
    }
}

#[component]
fn ShowBoardBody(board: Board) -> Element {
    let mut is_sharing = use_signal(|| false);
    let folder = board.folder.clone();
    rsx! {
        div { class: "flex min-h-11 items-center justify-between",
            ShowBackLink { to: Route::Folders {}, label: "Saved" }
            if board.can_share && !board.items.is_empty() {
                button { r#type: "button", class: TEXT_BUTTON, onclick: move |_| is_sharing.set(true), "Share" }
            }
        }
        div { class: "flex flex-col gap-1",
            h1 { class: "break-words text-[1.75rem] font-bold leading-9 tracking-tight text-foreground", "{folder.name}" }
            p { class: "text-base leading-6 text-muted-foreground", "{format_board_line(&folder)}" }
        }
        if board.items.is_empty() {
            ShowEmptyBoard {}
        }
        div { class: "flex flex-col gap-3",
            for item in board.items.clone() {
                ShowBoardItem { key: "{item.id}", post_id: board.find_post(&item.target_id), answers: board.answers.iter().filter(|answer| answer.bookmark_id == item.id).cloned().collect::<Vec<_>>(), item }
            }
        }
        ShowDeleteBoard { id: folder.id.clone() }
        if is_sharing() {
            ShowShareSheet { folder, on_close: move |()| is_sharing.set(false) }
        }
    }
}

#[component]
fn ShowEmptyBoard() -> Element {
    let to = Route::Ads {
        list: ListQuery::default(),
    };
    rsx! {
        div { class: "flex flex-col items-start gap-4 rounded-lg bg-muted p-5",
            p { class: "text-base leading-6 text-foreground", "This board is empty. Select Save on an ad that you like." }
            Link { to, class: "inline-flex h-12 items-center rounded-lg bg-primary px-5 text-base font-semibold text-primary-foreground hover:bg-primary/85", "Find ads" }
            ShowAddLink {}
        }
    }
}

fn start_restore(id: String, saved: SavedItems, toasts: Toasts) {
    spawn_forever(async move {
        match restore_folder(&id).await {
            Ok(_) => saved.refresh().await,
            Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
        }
    });
}

#[component]
fn ShowDeleteBoard(id: String) -> Element {
    let toasts = use_toasts();
    let saved = use_saved_items();
    let pages = navigator();
    let start = move |()| {
        let id = id.clone();
        spawn_forever(async move {
            match delete_folder(&id).await {
                Ok(folder) => {
                    let undo = move || start_restore(id.clone(), saved, toasts);
                    let action = ToastAction::build("Undo", undo);
                    toasts.show_action(format!("Deleted {}", folder.name), action);
                    pages.replace(Route::Folders {});
                    saved.refresh().await;
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    rsx! {
        ShowLongPress { label: "Delete this board", class: "h-11 w-fit cursor-pointer text-base font-semibold text-muted-foreground hover:text-foreground hover:underline rounded-md px-3", on_done: start }
    }
}
