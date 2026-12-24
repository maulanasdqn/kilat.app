use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::folder_calls::save_to_last;
use crate::api::folder_types::BookmarkDraft;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::late_state::save_state;
use crate::ui::toast::use_toasts;
use crate::ui::toast::ToastAction;
use crate::ui::toast::Toasts;
use crate::views::saved_items::use_saved_items;
use crate::views::saved_items::SavedItems;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SaveLook {
    #[default]
    Icon,
    Wide,
    Main,
}

#[derive(Clone, Copy)]
pub struct SaveTarget(pub Signal<Option<BookmarkDraft>>);

#[derive(Clone, Copy)]
struct SaveContext {
    toasts: Toasts,
    saved: SavedItems,
    target: Signal<Option<BookmarkDraft>>,
}

pub fn install_save_target() -> SaveTarget {
    use_context_provider(|| SaveTarget(Signal::new(None)))
}

fn start_saving(context: SaveContext, draft: BookmarkDraft, is_busy: Signal<bool>) {
    let SaveContext {
        toasts,
        saved,
        target,
    } = context;
    save_state(is_busy, true);
    spawn_forever(async move {
        let answer = save_to_last(&draft).await;
        save_state(is_busy, false);
        match answer {
            Ok(item) => {
                saved.add(item.bookmark.build_saved());
                let action = ToastAction::build("Change board", move || {
                    let mut target = target;
                    target.set(Some(draft.clone()));
                });
                toasts.show_action(format!("Saved to {}", item.folder.name), action);
            }
            Err(error) => toasts.show_error(&error, move || {
                start_saving(context, draft.clone(), is_busy);
            }),
        }
    });
}

fn find_wide_look(look: SaveLook, is_saved: bool) -> &'static str {
    match look {
        _ if is_saved => "border-transparent bg-muted text-foreground",
        SaveLook::Main => {
            "border-transparent bg-primary text-primary-foreground hover:bg-primary/85"
        }
        _ => "border-foreground/40 text-foreground hover:bg-muted",
    }
}

#[component]
pub fn ShowSaveButton(draft: BookmarkDraft, #[props(default)] look: SaveLook) -> Element {
    let SaveTarget(mut target) = use_context::<SaveTarget>();
    let context = SaveContext {
        toasts: use_toasts(),
        saved: use_saved_items(),
        target,
    };
    let is_busy = use_signal(|| false);
    let is_saved = context.saved.is_saved(&draft);
    let label = if is_saved { "Saved" } else { "Save" };
    let hint = format!("{label}: {}", draft.title);
    let start = move |event: MouseEvent| {
        event.stop_propagation();
        if is_saved {
            target.set(Some(draft.clone()));
        } else if !is_busy() {
            start_saving(context, draft.clone(), is_busy);
        }
    };
    if look == SaveLook::Icon {
        let state = if is_saved {
            "border-primary/50 text-primary"
        } else {
            "border-border text-muted-foreground hover:text-primary"
        };
        return rsx! {
            button { r#type: "button", class: "inline-flex h-11 cursor-pointer items-center gap-2 rounded-md border bg-background/85 px-3 text-sm font-semibold transition-colors {state}", aria_label: hint, onclick: start,
                ShowIcon { name: if is_saved { IconName::Check } else { IconName::Bookmark }, class: "size-4" }
                "{label}"
            }
        };
    }
    let state = find_wide_look(look, is_saved);
    rsx! {
        button { r#type: "button", class: "inline-flex h-12 w-full cursor-pointer items-center justify-center gap-2 rounded-lg border text-base font-semibold transition-colors {state}", aria_label: hint, onclick: start,
            if is_saved { ShowIcon { name: IconName::Check } }
            "{label}"
        }
    }
}
