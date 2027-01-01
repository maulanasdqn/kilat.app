mod ad_form;
pub mod add_ad;
pub mod added_ad;
mod form_picture;
pub mod link_words;
mod screenshot;
pub mod version_save;

use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::folder_calls::create_folder;
use crate::api::folder_types::Folder;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::views::board_words::format_board_line;
use crate::views::discover::ShowDiscoverTop;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::saved_items::use_saved_items;

#[component]
pub fn ShowFolders() -> Element {
    let saved = use_saved_items();
    let folders = use_api(move || {
        saved.read_revision();
        async move { fetch_json::<Vec<Folder>>("/folders").await }
    });
    rsx! {
        ShowDiscoverTop {}
        div { class: "flex flex-col gap-6",
            match &*folders.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error: error.clone() } },
                Some(Ok(rows)) => rsx! {
                    if rows.is_empty() {
                        div { class: "flex flex-col gap-2",
                            h2 { class: "text-xl font-bold text-foreground", "You have no boards" }
                            p { class: "text-base leading-6 text-muted-foreground", "Select Save on an ad, a product or a shop. kilat makes your first board." }
                        }
                    }
                    ShowAddLink { is_main: rows.is_empty() }
                    div { class: "motion-stagger grid gap-4 sm:grid-cols-2 xl:grid-cols-3",
                        for folder in rows.clone() {
                            ShowBoardRow { key: "{folder.id}", folder }
                        }
                    }
                    ShowNewBoardForm {}
                },
            }
        }
    }
}

#[component]
pub fn ShowAddLink(#[props(default)] is_main: bool) -> Element {
    let to = Route::AddAd {
        list: ListQuery::default(),
    };
    let look = if is_main {
        "bg-primary text-primary-foreground hover:bg-primary/85"
    } else {
        "border border-foreground/40 text-foreground hover:bg-muted"
    };
    rsx! {
        Link { to, class: "inline-flex h-12 w-full items-center justify-center gap-2 rounded-lg px-5 text-base font-semibold sm:w-fit {look}",
            ShowIcon { name: IconName::Plus, class: "size-5" }
            "Add an ad"
        }
    }
}

#[component]
fn ShowBoardRow(folder: Folder) -> Element {
    let to = Route::Board {
        id: folder.id.clone(),
    };
    rsx! {
        Link { to, class: "motion-lift group flex flex-col gap-5 rounded-2xl border border-border bg-card p-5 outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "flex items-center justify-between",
                span { class: "flex size-11 items-center justify-center rounded-xl bg-brand/15 text-brand",
                    ShowIcon { name: IconName::Bookmark, class: "size-5" }
                }
                ShowIcon { name: IconName::ArrowRight, class: "size-4 text-muted-foreground transition-transform group-hover:translate-x-0.5" }
            }
            div { class: "min-w-0",
                p { class: "break-words text-lg font-semibold leading-7 text-foreground", "{folder.name}" }
                p { class: "text-sm leading-5 text-muted-foreground", "{format_board_line(&folder)}" }
            }
        }
    }
}

#[component]
fn ShowNewBoardForm() -> Element {
    let toasts = use_toasts();
    let pages = navigator();
    let mut name = use_signal(String::new);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let text = name().trim().to_string();
        if text.is_empty() {
            return;
        }
        spawn(async move {
            match create_folder(text).await {
                Ok(folder) => {
                    pages.push(Route::Board { id: folder.id });
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    rsx! {
        form { class: "flex max-w-xl gap-2", onsubmit: start,
            input { class: "h-12 min-w-0 flex-1 rounded-full border border-border bg-card px-5 text-base text-foreground outline-none placeholder:text-muted-foreground focus:border-primary", aria_label: "New board", placeholder: "New board", maxlength: 60, value: "{name}", oninput: move |event| name.set(event.value()) }
            button { class: "motion-press h-12 shrink-0 cursor-pointer rounded-full bg-foreground px-6 text-base font-semibold text-background hover:opacity-85", r#type: "submit", "Create" }
        }
    }
}
