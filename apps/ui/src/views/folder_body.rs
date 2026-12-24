use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::client::ApiTarget;
use crate::api::folder_calls::delete_bookmark;
use crate::api::folder_calls::delete_folder;
use crate::api::folder_types::Bookmark;
use crate::api::folder_types::Folder;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::route::Route;
use crate::ui::badge::BadgeVariant;
use crate::ui::badge::ShowBadge;
use crate::ui::card::ShowCard;
use crate::ui::empty_state::ShowEmptyState;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::views::format::format_noun_count;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;

pub fn get_kind_icon(kind: &str) -> IconName {
    match kind {
        "shop" => IconName::Store,
        "ad" => IconName::Megaphone,
        _ => IconName::ShoppingBag,
    }
}

#[component]
pub fn ShowFolderBody(
    folder: Folder,
    on_change: EventHandler<()>,
    on_delete: EventHandler<()>,
) -> Element {
    let path = format!("/folders/{}/bookmarks", folder.id);
    let mut bookmarks = use_api(move |connection| {
        let path = path.clone();
        async move {
            fetch_json::<Vec<Bookmark>>(ApiTarget::build_tenant_target(connection, &path)).await
        }
    });
    let folder_id = folder.id.clone();
    rsx! {
        ShowCard { class: "overflow-hidden",
            div { class: "flex items-center justify-between gap-3 border-b border-border p-4",
                div {
                    h2 { class: "font-semibold text-foreground", "{folder.name}" }
                    p { class: "text-xs text-muted-foreground", "{format_noun_count(folder.bookmark_count, \"item\")}" }
                }
                ShowDeleteFolderButton { id: folder.id.clone(), on_delete }
            }
            match &*bookmarks.read() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { div { class: "p-4", ShowErrorText { error: error.clone() } } },
                Some(Ok(rows)) if rows.is_empty() => rsx! {
                    ShowEmptyState { icon: IconName::Folder, title: "This folder is empty", description: "Use the folder button on a shop, an ad or a product to save it here." }
                },
                Some(Ok(rows)) => rsx! {
                    div { class: "motion-stagger grid grid-cols-1 gap-3 p-4 sm:grid-cols-2 xl:grid-cols-3",
                        for bookmark in rows.clone() {
                            ShowBookmarkCard { key: "{bookmark.id}", bookmark, folder_id: folder_id.clone(), on_remove: move |()| { bookmarks.restart(); on_change.call(()); } }
                        }
                    }
                },
            }
        }
    }
}

#[component]
fn ShowDeleteFolderButton(id: String, on_delete: EventHandler<()>) -> Element {
    let session = use_session();
    let toasts = use_toasts();
    let mut is_armed = use_signal(|| false);
    let start = move |_| {
        if !is_armed() {
            is_armed.set(true);
            return;
        }
        let id = id.clone();
        spawn(async move {
            match delete_folder(session, &id).await {
                Ok(folder) => {
                    toasts.show(
                        IconName::CircleCheck,
                        format!("Deleted the folder {}.", folder.name),
                    );
                    on_delete.call(());
                }
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    let style = if is_armed() {
        "border-destructive/60 text-destructive"
    } else {
        "border-border text-muted-foreground hover:text-foreground"
    };
    rsx! {
        button { class: "inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md border px-3 text-sm transition-colors {style}", onclick: start, onmouseleave: move |_| is_armed.set(false),
            ShowIcon { name: IconName::Trash, class: "size-3.5" }
            if is_armed() { "Click again to delete" } else { "Delete folder" }
        }
    }
}

#[component]
fn ShowBookmarkCard(bookmark: Bookmark, folder_id: String, on_remove: EventHandler<()>) -> Element {
    let session = use_session();
    let toasts = use_toasts();
    let id = bookmark.id.clone();
    let remove = move |_| {
        let (folder_id, id) = (folder_id.clone(), id.clone());
        spawn(async move {
            match delete_bookmark(session, &folder_id, &id).await {
                Ok(_) => on_remove.call(()),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    let icon = get_kind_icon(&bookmark.kind);
    rsx! {
        div { class: "motion-lift flex gap-3 rounded-lg border border-border bg-background/40 p-3",
            div { class: "grid size-14 shrink-0 place-items-center overflow-hidden rounded-md bg-muted text-muted-foreground",
                if let Some(url) = bookmark.image_url.clone() {
                    img { class: "size-full object-cover", src: "{url}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                } else {
                    ShowIcon { name: icon, class: "size-5" }
                }
            }
            div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
                p { class: "truncate text-sm font-medium text-foreground", title: "{bookmark.title}", "{bookmark.title}" }
                div { class: "flex items-center gap-2",
                    ShowBadge { variant: BadgeVariant::Secondary, "{bookmark.kind}" }
                    ShowBookmarkLink { bookmark: bookmark.clone() }
                    button { class: "ml-auto cursor-pointer text-muted-foreground hover:text-destructive", title: "Remove from the folder", onclick: remove,
                        ShowIcon { name: IconName::X, class: "size-4" }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowBookmarkLink(bookmark: Bookmark) -> Element {
    let style = "inline-flex items-center gap-1 text-xs text-muted-foreground hover:text-primary";
    if bookmark.kind == "shop" {
        return rsx! { Link { class: style, to: Route::ShopDetail { id: bookmark.target_id.clone() }, "Open" } };
    }
    let Some(link) = bookmark.link.clone() else {
        return rsx! {};
    };
    rsx! {
        a { class: style, href: "{link}", target: "_blank", rel: "noopener noreferrer",
            "Source"
            ShowIcon { name: IconName::ExternalLink, class: "size-3" }
        }
    }
}
