use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::folder_calls::save_all_versions;
use crate::api::folder_types::SavedVersions;
use crate::ui::button::ButtonVariant;
use crate::ui::button::ShowButton;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::late_state::save_state;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::bookmark_drafts::build_ad_bookmark;
use crate::views::saved_items::use_saved_items;
use crate::views::saved_items::SavedItems;

#[derive(Clone, Copy)]
struct SaveAllContext {
    toasts: Toasts,
    saved: SavedItems,
    is_busy: Signal<bool>,
}

pub fn format_saved_versions(answer: &SavedVersions) -> String {
    let count = answer.bookmarks.len();
    let board = &answer.folder.name;
    match count {
        0 => format!("All versions are in your boards. The last board is {board}."),
        1 => format!("Saved 1 version to {board}"),
        _ => format!("Saved {count} versions to {board}"),
    }
}

fn start_saving_all(context: SaveAllContext, ad_id: String) {
    let SaveAllContext {
        toasts,
        saved,
        is_busy,
    } = context;
    save_state(is_busy, true);
    spawn_forever(async move {
        let answer = save_all_versions(&ad_id).await;
        save_state(is_busy, false);
        match answer {
            Ok(answer) => {
                for bookmark in &answer.bookmarks {
                    saved.add(bookmark.build_saved());
                }
                toasts.show(IconName::CircleCheck, format_saved_versions(&answer));
            }
            Err(error) => toasts.show_error(&error, move || {
                start_saving_all(context, ad_id.clone());
            }),
        }
    });
}

#[component]
pub fn ShowSaveAllButton(ad_id: String, versions: Vec<Ad>) -> Element {
    let context = SaveAllContext {
        toasts: use_toasts(),
        saved: use_saved_items(),
        is_busy: use_signal(|| false),
    };
    let total = versions.len();
    let is_all_saved = versions
        .iter()
        .all(|ad| context.saved.is_saved(&build_ad_bookmark(ad)));
    if is_all_saved {
        return rsx! {
            p { class: "inline-flex min-h-11 items-center gap-2 text-base font-semibold text-foreground",
                ShowIcon { name: IconName::Check, class: "size-5 text-primary" }
                "All {total} versions are saved"
            }
        };
    }
    let is_busy = (context.is_busy)();
    rsx! {
        ShowButton { variant: ButtonVariant::Outline, disabled: is_busy,
            onclick: move |_| start_saving_all(context, ad_id.clone()),
            ShowIcon { name: IconName::Bookmark, class: "size-4" }
            "Save all {total} versions"
        }
    }
}

#[cfg(test)]
#[path = "version_save_tests.rs"]
mod tests;
