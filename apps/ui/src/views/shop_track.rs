use dioxus::prelude::*;

use crate::api::client::ApiAction;
use crate::api::follow_calls::save_tracking;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;

fn find_look(is_tracked: bool, is_wide: bool) -> &'static str {
    match (is_tracked, is_wide) {
        (true, _) => "border-transparent bg-muted text-foreground hover:bg-muted/70",
        (false, true) => "border-primary bg-primary text-primary-foreground hover:bg-primary/85",
        (false, false) => "border-foreground/40 text-foreground hover:bg-muted",
    }
}

fn find_label(is_tracked: bool, is_wide: bool) -> &'static str {
    match (is_tracked, is_wide) {
        (true, _) => "Following",
        (false, true) => "Follow this shop",
        (false, false) => "Follow",
    }
}

#[component]
pub fn ShowTrackButton(
    id: String,
    name: String,
    is_tracked: bool,
    #[props(default)] is_wide: bool,
) -> Element {
    let toasts = use_toasts();
    let mut tracked = use_signal(|| is_tracked);
    let mut is_running = use_signal(|| false);
    let toggle = move |_| {
        let id = id.clone();
        let action = if tracked() {
            ApiAction::Delete
        } else {
            ApiAction::Put
        };
        is_running.set(true);
        spawn(async move {
            match save_tracking(&id, action).await {
                Ok(shop) => tracked.set(shop.is_tracked),
                Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
            }
            is_running.set(false);
        });
    };
    let look = find_look(tracked(), is_wide);
    let label = find_label(tracked(), is_wide);
    let size = if is_wide {
        "h-14 w-full text-lg sm:w-80"
    } else {
        "h-11 shrink-0 text-[15px]"
    };
    rsx! {
        button { r#type: "button", class: "inline-flex cursor-pointer items-center justify-center rounded-lg border px-4 font-semibold transition-colors disabled:opacity-60 {size} {look}", aria_label: "{label}: {name}", aria_pressed: tracked(), disabled: is_running(), onclick: toggle, "{label}"
        }
    }
}
