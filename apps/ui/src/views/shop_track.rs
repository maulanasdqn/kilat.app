use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::ApiAction;
use crate::api::follow_calls::save_tracking;
use crate::ui::late_state::save_state;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;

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

#[derive(Clone)]
struct TrackChange {
    id: String,
    action: ApiAction,
    toasts: Toasts,
    tracked: Signal<bool>,
    is_running: Signal<bool>,
}

fn start_tracking(change: TrackChange) {
    save_state(change.is_running, true);
    spawn_forever(async move {
        let answer = save_tracking(&change.id, change.action).await;
        save_state(change.is_running, false);
        match answer {
            Ok(shop) => {
                save_state(change.tracked, shop.is_tracked);
            }
            Err(error) => {
                let toasts = change.toasts;
                toasts.show_error(&error, move || start_tracking(change.clone()));
            }
        }
    });
}

#[component]
pub fn ShowTrackButton(
    id: String,
    name: String,
    is_tracked: bool,
    #[props(default)] is_wide: bool,
) -> Element {
    let toasts = use_toasts();
    let tracked = use_signal(|| is_tracked);
    let is_running = use_signal(|| false);
    let toggle = move |_| {
        let id = id.clone();
        let action = if tracked() {
            ApiAction::Delete
        } else {
            ApiAction::Put
        };
        start_tracking(TrackChange {
            id,
            action,
            toasts,
            tracked,
            is_running,
        });
    };
    let look = find_look(tracked(), is_wide);
    let label = find_label(tracked(), is_wide);
    let size = if is_wide {
        "h-14 w-full text-lg sm:w-80"
    } else {
        "h-11 shrink-0 text-[0.9375rem]"
    };
    rsx! {
        button { r#type: "button", class: "inline-flex cursor-pointer items-center justify-center rounded-lg border px-4 font-semibold transition-colors disabled:opacity-60 {size} {look}", aria_label: "{label}: {name}", aria_pressed: tracked(), disabled: is_running(), onclick: toggle, "{label}"
        }
    }
}
