use dioxus::prelude::*;

use crate::api::client::send_action;
use crate::api::client::send_json;
use crate::api::client::ApiAction;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::api::session::Session;
use crate::api::shop_types::ShopCollectResponse;
use crate::api::shop_types::ShopRow;
use crate::api::types::CollectRequest;
use crate::ui::button::ShowButton;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;

const SHOPIFY_SOURCE: &str = "shopify";

async fn save_tracking(session: Session, id: &str, action: ApiAction) -> Result<ShopRow, ApiError> {
    let path = format!("/shops/{id}/tracked");
    send_action(
        ApiTarget::build_tenant_target(session.current(), &path),
        action,
    )
    .await
}

async fn create_tracked_shop(session: Session, domain: String) -> Result<ShopRow, ApiError> {
    let body = CollectRequest {
        source: SHOPIFY_SOURCE.to_string(),
        query: domain,
    };
    let answer: ShopCollectResponse = send_json(
        ApiTarget::build_tenant_target(session.current(), "/collect"),
        &body,
    )
    .await?;
    let shop = answer
        .shop
        .ok_or_else(|| ApiError::Network("The collection returned no shop.".to_string()))?;
    save_tracking(session, &shop.id, ApiAction::Put).await
}

#[derive(Clone, Copy)]
struct TrackState {
    domain: Signal<String>,
    is_running: Signal<bool>,
    session: Session,
    toasts: Toasts,
}

fn start_tracking(mut state: TrackState, on_tracked: EventHandler<ShopRow>) {
    let text = (state.domain)().trim().to_string();
    if text.is_empty() || (state.is_running)() {
        return;
    }
    state.is_running.set(true);
    spawn(async move {
        match create_tracked_shop(state.session, text).await {
            Ok(shop) => {
                let message = format!("kilat now tracks {}.", shop.domain);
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
pub fn ShowTrackForm(on_tracked: EventHandler<ShopRow>) -> Element {
    let state = TrackState {
        domain: use_signal(String::new),
        is_running: use_signal(|| false),
        session: use_session(),
        toasts: use_toasts(),
    };
    let TrackState {
        mut domain,
        is_running,
        ..
    } = state;
    rsx! {
        div { class: "flex flex-col gap-2 border-b border-border p-4 sm:flex-row sm:items-center",
            label { class: "flex h-9 flex-1 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-sm focus-within:border-primary/50",
                ShowIcon { name: IconName::Store, class: "text-muted-foreground" }
                input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder: "Track a Shopify shop, for example allbirds.com", value: "{domain}",
                    oninput: move |event| domain.set(event.value()),
                    onkeydown: move |event| if event.key() == Key::Enter { start_tracking(state, on_tracked) },
                }
            }
            ShowButton { disabled: is_running(), onclick: move |_| start_tracking(state, on_tracked),
                ShowIcon { name: if is_running() { IconName::Loader } else { IconName::Bookmark }, class: if is_running() { "animate-spin" } else { "" } }
                if is_running() { "Collecting" } else { "Track shop" }
            }
        }
    }
}

#[component]
pub fn ShowTrackButton(id: String, is_tracked: bool) -> Element {
    let session = use_session();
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
            match save_tracking(session, &id, action).await {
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
            if tracked() { "Tracked" } else { "Track" }
        }
    }
}
