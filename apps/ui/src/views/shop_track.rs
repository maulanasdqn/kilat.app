use dioxus::prelude::*;

use crate::api::client::ApiAction;
use crate::api::follow_calls::save_tracking;
use crate::ui::icon::IconName;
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
        "border-border text-foreground hover:bg-muted"
    } else {
        "border-primary bg-primary text-primary-foreground hover:bg-primary/85"
    };
    rsx! {
        button { r#type: "button", class: "inline-flex h-11 cursor-pointer items-center rounded-md border px-5 text-[15px] font-semibold transition-colors {style}", onclick: toggle,
            if tracked() { "Following" } else { "Follow" }
        }
    }
}
