use dioxus::prelude::*;

use crate::api::plan_types::PostedTurn;
use crate::api::post_types::Post;
use crate::api::session::use_session;
use crate::browser::move_to_field;
use crate::route::Route;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::ShowPostPicture;
use crate::views::publish::day_choice::DayTurn;
use crate::views::publish::day_choice::ShowDayChoice;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::post_loader::TITLE;
use crate::views::publish::round_words::can_add_numbers;
use crate::views::publish::round_words::format_out_line;
use crate::views::publish::round_words::format_turn_day;

const CHANGE: &str = "inline-flex min-h-11 shrink-0 cursor-pointer items-center text-base \
    font-semibold text-foreground underline underline-offset-4";

#[component]
pub fn ShowPosted(post: Post, on_change: EventHandler<Post>) -> Element {
    let has_results = use_session().can_write();
    if post.posted.is_empty() {
        return rsx! { ShowNoPlan { id: post.id } };
    }
    rsx! {
        div { class: "flex items-start justify-between gap-4",
            div { class: "flex min-w-0 flex-col gap-2",
                h1 { class: TITLE, "It is out" }
                p { role: "status", class: "text-base leading-6 text-muted-foreground", "{format_out_line(&post, has_results)}" }
            }
            ShowPostPicture { image: post.product.image_source(), class: "size-16" }
        }
        ul { class: "flex flex-col divide-y divide-border border-y border-border",
            for turn in post.round.clone() {
                ShowOutPlace { key: "{turn.place.get_name()}", id: post.id.clone(), turn, on_change }
            }
        }
        div { class: "flex flex-col gap-3",
            Link { to: Route::Create {}, class: MAIN, "Plan the next one" }
            Link { to: Route::Publish {}, class: TEXT_LINK, "See my week" }
        }
    }
}

#[component]
fn ShowNoPlan(id: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "This post has no plan" }
            p { role: "status", class: "text-base leading-6 text-muted-foreground", "Choose where to post it first" }
        }
        div { class: "flex flex-col gap-3",
            Link { to: Route::Places { id }, class: MAIN, "Plan this post" }
            Link { to: Route::Publish {}, class: TEXT_LINK, "See my week" }
        }
    }
}

fn build_day_turn(id: &str, turn: &PostedTurn) -> DayTurn {
    DayTurn {
        post_id: id.to_string(),
        place: turn.place,
        posted_at: turn.posted_at.clone(),
        date: turn.local.date.clone(),
        day: turn.local.day.clone(),
    }
}

#[component]
fn ShowOutPlace(id: String, turn: PostedTurn, on_change: EventHandler<Post>) -> Element {
    let mut is_open = use_signal(|| false);
    let name = turn.place.get_name();
    let (line, label) = if is_open() {
        ("When did you post it?".to_string(), "Close")
    } else {
        (format_turn_day(&turn), "Change")
    };
    let row = build_day_turn(&id, &turn);
    let save = move |changed: Post| {
        is_open.set(false);
        on_change.call(changed);
        move_to_field(&format!("change-{name}"));
    };
    rsx! {
        li { class: "flex flex-col gap-3 py-3",
            div { class: "flex items-center justify-between gap-4",
                div { class: "min-w-0",
                    p { class: "text-base font-semibold leading-6 text-foreground", "{name}" }
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
                }
                if !turn.is_auto {
                    button { id: "change-{name}", r#type: "button", class: CHANGE, aria_label: "{label} {name}", aria_expanded: "{is_open}", onclick: move |_| is_open.toggle(), "{label}" }
                } else if let Some(link) = turn.link.clone() {
                    a { href: "{link}", target: "_blank", rel: "noopener noreferrer", class: CHANGE, "See it on your site" }
                }
            }
            if is_open() {
                ShowDayChoice { turn: row, on_change: save }
            } else {
                ShowNumbersLink { id, turn }
            }
        }
    }
}

#[component]
fn ShowNumbersLink(id: String, turn: PostedTurn) -> Element {
    if !use_session().can_write() || !can_add_numbers(&turn) {
        return rsx! {};
    }
    let label = format!("Add the numbers of {}", turn.place.get_name());
    let turn = turn.turn;
    rsx! {
        Link { to: Route::OneResult { id, turn }, class: "{CHANGE} w-fit", aria_label: "{label}", "Add the numbers" }
    }
}
