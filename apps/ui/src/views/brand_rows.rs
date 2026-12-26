use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::brand_types::FollowedBrand;
use crate::api::client::ApiError;
use crate::api::follow_calls::delete_follow;
use crate::api::follow_calls::save_follow;
use crate::ui::late_state::save_state;
use crate::ui::toast::use_toasts;
use crate::ui::toast::Toasts;
use crate::views::ads::build_rival_route;
use crate::views::brand_words::format_brand_facts;

const BUTTON: &str = "h-11 shrink-0 cursor-pointer rounded-lg px-4 text-[0.9375rem] font-semibold transition-colors disabled:cursor-default disabled:opacity-60";

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FollowState {
    Following,
    Open,
}

#[derive(Clone)]
struct FollowChange {
    row: FollowedBrand,
    state: FollowState,
    toasts: Toasts,
    is_running: Signal<bool>,
    on_change: EventHandler<()>,
}

fn start_follow(change: FollowChange) {
    save_state(change.is_running, true);
    spawn_forever(async move {
        let answer = save_follow_state(&change.row, change.state).await;
        let is_here = save_state(change.is_running, false);
        match answer {
            Ok(()) if is_here => change.on_change.call(()),
            Ok(()) => {}
            Err(error) => {
                let toasts = change.toasts;
                toasts.show_error(&error, move || start_follow(change.clone()));
            }
        }
    });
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

fn find_first_letter(name: &str) -> String {
    name.chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string()
}

#[component]
fn ShowBrandRow(row: FollowedBrand, state: FollowState, on_change: EventHandler<()>) -> Element {
    let name = row.brand.clone();
    let facts = format_brand_facts(&row);
    rsx! {
        div { class: "flex min-h-18 items-center gap-4 py-3",
            Link { to: build_rival_route(&name), class: "group flex min-w-0 flex-1 items-center gap-3 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
                span { class: "flex size-10 shrink-0 items-center justify-center rounded-full bg-muted text-sm font-semibold text-foreground transition-colors group-hover:bg-brand group-hover:text-black", "{find_first_letter(&name)}" }
                div { class: "min-w-0",
                    p { class: "truncate text-base font-semibold text-foreground group-hover:underline", "{name}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{facts}" }
                }
            }
            ShowFollowButton { row, state, on_change }
        }
    }
}

#[component]
pub fn ShowFollowButton(
    row: FollowedBrand,
    state: FollowState,
    on_change: EventHandler<()>,
) -> Element {
    let toasts = use_toasts();
    let is_running = use_signal(|| false);
    let name = row.brand.clone();
    let (label, look) = match state {
        FollowState::Following => ("Following", "bg-muted text-foreground hover:bg-muted/70"),
        FollowState::Open => (
            "Follow",
            "border border-foreground/40 text-foreground hover:bg-muted",
        ),
    };
    let change = move |_| {
        start_follow(FollowChange {
            row: row.clone(),
            state,
            toasts,
            is_running,
            on_change,
        });
    };
    rsx! {
        button { class: "{BUTTON} {look}", aria_label: "{label} {name}", aria_pressed: state == FollowState::Following, disabled: is_running(), onclick: change, "{label}" }
    }
}
