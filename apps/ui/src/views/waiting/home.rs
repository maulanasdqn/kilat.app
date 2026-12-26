use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::waiting_types::load_waiting;
use crate::browser::wait_for_return;
use crate::route::Route;
use crate::views::results::ShowAskedResult;
use crate::views::waiting::home_work::HomeWork;
use crate::views::waiting::item::ShowWaitingItem;
use crate::views::waiting::waiting_words::format_waiting_title;
use crate::views::waiting::waiting_words::list_waiting_items;
use crate::views::waiting::waiting_words::WaitingItem;
use crate::views::week::ShowHomeWeek;

#[component]
pub fn ShowHomeWaiting(has_week: bool, mut work: Signal<HomeWork>) -> Element {
    let mut waiting = use_api(load_waiting);
    use_future(move || async move {
        loop {
            wait_for_return().await;
            waiting.restart();
        }
    });
    let items = match &*waiting.read() {
        Some(Ok(rows)) => list_waiting_items(rows),
        _ => Vec::new(),
    };
    let ids: Vec<String> = match &*waiting.read() {
        Some(Ok(rows)) => rows.iter().map(|row| row.post.id.clone()).collect(),
        _ => Vec::new(),
    };
    let has_answer = waiting.read().is_some();
    let has_items = has_answer.then_some(!items.is_empty());
    use_effect(use_reactive!(|has_items| {
        if work.peek().has_items != has_items && has_items.is_some() {
            work.write().has_items = has_items;
        }
    }));
    rsx! {
        ShowWaitingPart { items, has_answer, on_change: move |()| waiting.restart() }
        if has_week && has_answer {
            ShowHomeWeek { waiting: ids, on_change: move |()| waiting.restart() }
        }
    }
}

#[component]
fn ShowWaitingPart(
    items: Vec<WaitingItem>,
    has_answer: bool,
    on_change: EventHandler<()>,
) -> Element {
    let count = items.len();
    let Some(first) = items.into_iter().next() else {
        return if has_answer {
            rsx! { ShowAskedResult {} }
        } else {
            rsx! { div { class: "mt-4 h-40 animate-pulse rounded-lg bg-muted", aria_hidden: true } }
        };
    };
    let title = format_waiting_title(count);
    rsx! {
        section { class: "mt-4 flex flex-col gap-3", aria_label: "{title}",
            if count > 1 {
                div { class: "flex items-center justify-between gap-4",
                    p { class: "text-base font-semibold leading-6 text-foreground", "{title}" }
                    Link { to: Route::Waiting {}, class: "inline-flex min-h-11 shrink-0 items-center text-base font-semibold text-foreground underline-offset-4 hover:underline", aria_label: "All {count}. {title}", "All {count}" }
                }
            }
            ShowWaitingItem { item: first, is_first: true, on_change }
        }
    }
}
