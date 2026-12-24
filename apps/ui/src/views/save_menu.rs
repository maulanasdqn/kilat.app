use dioxus::prelude::*;

use crate::api::folder_types::BookmarkDraft;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SaveLook {
    #[default]
    Icon,
    Wide,
}

#[derive(Clone, Copy)]
pub struct SaveTarget(pub Signal<Option<BookmarkDraft>>);

pub fn install_save_target() -> SaveTarget {
    use_context_provider(|| SaveTarget(Signal::new(None)))
}

#[component]
pub fn ShowSaveButton(draft: BookmarkDraft, #[props(default)] look: SaveLook) -> Element {
    let SaveTarget(mut target) = use_context::<SaveTarget>();
    let is_open = target.read().as_ref() == Some(&draft);
    let state = if is_open {
        "border-primary/50 text-primary"
    } else {
        "border-border text-muted-foreground hover:text-primary"
    };
    let open = move |event: MouseEvent| {
        event.stop_propagation();
        target.set(Some(draft.clone()));
    };
    if look == SaveLook::Icon {
        return rsx! {
            button { class: "grid size-9 cursor-pointer place-items-center rounded-md border bg-background/85 transition-colors {state}", title: "Save to a folder", aria_label: "Save to a folder", onclick: open,
                ShowIcon { name: IconName::FolderPlus, class: "size-4" }
            }
        };
    }
    rsx! {
        button { class: "h-12 w-full cursor-pointer rounded-lg border border-foreground/40 text-base font-semibold text-foreground transition-colors hover:bg-muted", aria_expanded: is_open, onclick: open, "Save" }
    }
}
