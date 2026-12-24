use dioxus::prelude::*;

use crate::api::client::ApiAction;
use crate::api::follow_calls::save_tracking;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;

#[component]
pub fn ShowTrackButton(id: String, is_tracked: bool) -> Element {
    let toasts = use_toasts();
    let mut tracked = use_signal(|| is_tracked);
    let toggle = move |_| {
        let id = id.clone();
        let action = if tracked() {
            ApiAction::Delete
        } else {
            ApiAction::Put
        };
        spawn(async move {
            match save_tracking(&id, action).await {
                Ok(shop) => tracked.set(shop.is_tracked),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
        });
    };
    let style = if tracked() {
        "border-primary/50 text-primary"
    } else {
        "border-border text-muted-foreground hover:text-foreground"
    };
    rsx! {
        button { class: "inline-flex h-8 cursor-pointer items-center gap-1.5 rounded-md border px-3 text-sm transition-colors {style}", onclick: toggle,
            ShowIcon { name: IconName::Bookmark, class: if tracked() { "size-3.5 fill-current" } else { "size-3.5" } }
            if tracked() { "Following" } else { "Follow" }
        }
    }
}
