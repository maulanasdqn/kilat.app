use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::folder_calls::delete_bookmark;
use crate::api::folder_calls::restore_bookmark;
use crate::api::folder_types::BoardAnswer;
use crate::api::folder_types::Bookmark;
use crate::api::media::build_small_source;
use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::ad_words::format_ad_title;
use crate::views::board_answers::ShowAnswers;
use crate::views::board_note::ShowNote;
use crate::views::board_words::format_item_line;
use crate::views::board_words::format_saved_day;
use crate::views::saved_items::use_saved_items;
use crate::views::saved_items::SavedItems;
use crate::views::text_language::find_ad_language;

fn build_item_route(item: &Bookmark) -> Route {
    let id = item.target_id.clone();
    match item.kind.as_str() {
        "shop" => Route::ShopDetail { id },
        "ad" => Route::AdPage { id },
        _ => Route::ProductPage { id },
    }
}

fn start_restore(item: Bookmark, saved: SavedItems, toasts: Toasts) {
    spawn_forever(async move {
        match restore_bookmark(&item.folder_id, &item.id).await {
            Ok(bookmark) => saved.add(bookmark.build_saved()),
            Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
        }
    });
}

fn start_delete(item: Bookmark, saved: SavedItems, toasts: Toasts) {
    spawn_forever(async move {
        match delete_bookmark(&item.folder_id, &item.id).await {
            Ok(_) => {
                saved.delete(&item.id);
                let undo = move || start_restore(item.clone(), saved, toasts);
                toasts.show_action("Removed from the board", ToastAction::build("Undo", undo));
            }
            Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
        }
    });
}

#[component]
pub fn ShowBoardItem(item: Bookmark, answers: Vec<BoardAnswer>) -> Element {
    let toasts = use_toasts();
    let saved = use_saved_items();
    let title = item
        .ad
        .as_ref()
        .map_or_else(|| item.title.clone(), format_ad_title);
    let lang = item.ad.as_ref().and_then(find_ad_language);
    let can_make = item.kind == "ad" && use_session().can_write();
    let removed = item.clone();
    rsx! {
        article { class: "flex flex-col gap-3 rounded-lg bg-muted p-3",
            div { class: "group relative flex gap-4 rounded-lg focus-within:ring-2 focus-within:ring-ring",
                ShowItemPicture { image: item.image_source().map(build_small_source), kind: item.kind.clone() }
                div { class: "flex min-w-0 flex-1 flex-col gap-1 py-1",
                    Link { to: build_item_route(&item), class: "line-clamp-3 break-words text-base font-semibold leading-6 text-foreground outline-none after:absolute after:inset-0 after:rounded-lg group-hover:underline", lang, "{title}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_item_line(&item)}" }
                    if let Some(day) = format_saved_day(&item) {
                        p { class: "text-sm leading-5 text-muted-foreground", "{day}" }
                    }
                }
            }
            if can_make {
                Link { to: Route::MakeVersion { id: item.target_id.clone() }, class: "flex h-12 w-full items-center justify-center rounded-lg border border-foreground/40 text-base font-semibold text-foreground hover:bg-background", "Make my version" }
            }
            ShowAnswers { answers }
            ShowNote { item: item.clone(),
                ShowLongPress { label: "Remove", class: "h-11 w-fit cursor-pointer px-1 text-[0.9375rem] font-semibold text-muted-foreground hover:text-foreground hover:underline rounded-md px-3", on_done: move |()| start_delete(removed.clone(), saved, toasts) }
            }
        }
    }
}

fn get_kind_icon(kind: &str) -> IconName {
    match kind {
        "shop" => IconName::Store,
        "ad" => IconName::Megaphone,
        _ => IconName::ShoppingBag,
    }
}

#[component]
fn ShowItemPicture(image: Option<String>, kind: String) -> Element {
    let mut is_broken = use_signal(|| false);
    rsx! {
        div { class: "grid h-29 w-24 shrink-0 place-items-center overflow-hidden rounded-md bg-background text-muted-foreground",
            if let Some(image) = image.filter(|_| !is_broken()) {
                img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer", onerror: move |_| is_broken.set(true) }
            } else {
                ShowIcon { name: get_kind_icon(&kind), class: "size-6" }
            }
        }
    }
}
