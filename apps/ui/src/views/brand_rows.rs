use dioxus::prelude::*;

use crate::api::brand_types::FollowedBrand;
use crate::api::client::ApiError;
use crate::api::follow_calls::create_tracked_shop;
use crate::api::follow_calls::delete_follow;
use crate::api::follow_calls::save_follow;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::account::confirm_sheet::ShowConfirmSheet;
use crate::views::ads::build_brand_route;
use crate::views::brand_words::format_brand_facts;

const BUTTON: &str = "h-11 shrink-0 cursor-pointer rounded-lg px-4 text-[15px] font-semibold transition-colors disabled:cursor-default disabled:opacity-60";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FollowState {
    Following,
    Open,
}

fn show_change(toasts: Toasts, answer: Result<(), ApiError>, on_change: EventHandler<()>) {
    match answer {
        Ok(()) => on_change.call(()),
        Err(error) => toasts.show(IconName::CircleAlert, error.to_string()),
    }
}

async fn save_follow_state(row: &FollowedBrand, state: FollowState) -> Result<(), ApiError> {
    match state {
        FollowState::Open => save_follow(row).await,
        FollowState::Following => delete_follow(row).await,
    }
}

#[component]
pub fn ShowBrandRows(
    rows: Vec<FollowedBrand>,
    state: FollowState,
    on_change: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "divide-y divide-border",
            for row in rows {
                ShowBrandRow { key: "{row.brand}", row, state, on_change }
            }
        }
    }
}

#[component]
fn ShowBrandRow(row: FollowedBrand, state: FollowState, on_change: EventHandler<()>) -> Element {
    let toasts = use_toasts();
    let mut is_running = use_signal(|| false);
    let to = match row.shop_id.clone() {
        Some(id) => Route::ShopDetail { id },
        None => build_brand_route(&row.brand),
    };
    let facts = format_brand_facts(&row);
    let name = row.brand.clone();
    let (label, look) = match state {
        FollowState::Following => ("Following", "bg-muted text-foreground hover:bg-muted/70"),
        FollowState::Open => (
            "Follow",
            "border border-foreground/40 text-foreground hover:bg-muted",
        ),
    };
    let change = move |_| {
        let row = row.clone();
        is_running.set(true);
        spawn(async move {
            show_change(toasts, save_follow_state(&row, state).await, on_change);
            is_running.set(false);
        });
    };
    rsx! {
        div { class: "flex min-h-[72px] items-center gap-4 py-3",
            Link { to, class: "group min-w-0 flex-1 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
                p { class: "truncate text-base font-semibold text-foreground group-hover:underline", "{name}" }
                p { class: "text-[15px] leading-6 text-muted-foreground", "{facts}" }
            }
            button { class: "{BUTTON} {look}", aria_label: "{label} {name}", aria_pressed: state == FollowState::Following, disabled: is_running(), onclick: change, "{label}" }
        }
    }
}

#[component]
pub fn ShowFollowAddress(domain: String, on_change: EventHandler<()>) -> Element {
    let toasts = use_toasts();
    let mut is_running = use_signal(|| false);
    let mut waiting = use_signal(|| None::<String>);
    let label = if is_running() {
        "One moment, we read the shop".to_string()
    } else {
        format!("Follow {domain}")
    };
    let follow = move |_| {
        let domain = domain.clone();
        is_running.set(true);
        spawn(async move {
            match create_tracked_shop(domain).await {
                Ok(answer) if answer.waiting_for.is_some() => waiting.set(answer.waiting_for),
                answer => show_change(toasts, answer.map(|_| ()), on_change),
            }
            is_running.set(false);
        });
    };
    rsx! {
        button { class: "min-h-12 w-full cursor-pointer break-words rounded-lg border border-foreground/40 px-5 py-2 text-base font-semibold text-foreground hover:bg-muted disabled:opacity-60 sm:w-auto sm:self-start", disabled: is_running(), onclick: follow, "{label}" }
        if let Some(name) = waiting() {
            ShowConfirmSheet { name, on_close: move |()| waiting.set(None) }
        }
    }
}
