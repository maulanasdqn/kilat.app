use dioxus::prelude::*;

use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::shop_types::ShopRow;
use crate::api::shop_types::TrackShopRequest;
use crate::ui::button::Button;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;

async fn save_tracking(id: &str, action: ApiAction) -> Result<ShopRow, ApiError> {
    let path = format!("/shops/{id}/tracked");
    send_action(&path, action).await
}

async fn create_tracked_shop(domain: String) -> Result<ShopRow, ApiError> {
    send_json("/shops/tracked", &TrackShopRequest { domain }).await
}

#[derive(Clone, Copy)]
struct TrackState {
    domain: Signal<String>,
    is_running: Signal<bool>,
    toasts: Toasts,
}

fn start_tracking(mut state: TrackState, on_tracked: EventHandler<ShopRow>) {
    let text = (state.domain)().trim().to_string();
    if text.is_empty() || (state.is_running)() {
        return;
    }
    state.is_running.set(true);
    spawn(async move {
        match create_tracked_shop(text).await {
            Ok(shop) => {
                let message = format!("You now follow {}.", shop.domain);
                state.toasts.show(IconName::CircleCheck, message);
                state.domain.set(String::new());
                on_tracked.call(shop);
            }
            Err(error) => state.toasts.show(IconName::CircleAlert, error.to_string()),
        }
        state.is_running.set(false);
    });
}

#[component]
pub fn TrackForm(on_tracked: EventHandler<ShopRow>) -> Element {
    let state = TrackState {
        domain: use_signal(String::new),
        is_running: use_signal(|| false),
        toasts: use_toasts(),
    };
    let TrackState {
        mut domain,
        is_running,
        ..
    } = state;
    rsx! {
        div { class: "flex flex-col gap-2 border-b border-border p-4 sm:flex-row sm:items-center",
            label { class: "flex h-12 items-center sm:h-10 sm:flex-1 gap-2 rounded-md border border-border bg-background/60 px-3 text-sm focus-within:border-primary/50",
                Icon { name: IconName::Store, class: "text-muted-foreground" }
                input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder: "Shop address, such as yourshop.com", value: "{domain}",
                    oninput: move |event| domain.set(event.value()),
                    onkeydown: move |event| if event.key() == Key::Enter { start_tracking(state, on_tracked) },
                }
            }
            Button { disabled: is_running(), onclick: move |_| start_tracking(state, on_tracked),
                Icon { name: if is_running() { IconName::Loader } else { IconName::Bookmark }, class: if is_running() { "animate-spin" } else { "" } }
                if is_running() { "One moment" } else { "Follow this shop" }
            }
        }
    }
}

#[component]
pub fn TrackButton(id: String, is_tracked: bool) -> Element {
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
            Icon { name: IconName::Bookmark, class: if tracked() { "size-3.5 fill-current" } else { "size-3.5" } }
            if tracked() { "Following" } else { "Follow" }
        }
    }
}
