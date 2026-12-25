use dioxus::prelude::*;

use crate::api::session::use_api;
use crate::api::waiting_types::load_waiting;
use crate::browser::wait_for_return;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::waiting::item::ShowWaitingItem;
use crate::views::waiting::waiting_words::format_waiting_title;
use crate::views::waiting::waiting_words::list_waiting_items;
use crate::views::waiting::waiting_words::WaitingItem;

#[component]
pub fn ShowWaiting() -> Element {
    let mut waiting = use_api(load_waiting);
    use_future(move || async move {
        loop {
            wait_for_return().await;
            waiting.restart();
        }
    });
    let answer = waiting.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-6",
            ShowBackLink { to: Route::Dashboard {}, label: "Home" }
            match answer {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(rows)) => rsx! { ShowWaitingList { items: list_waiting_items(&rows), on_change: move |()| waiting.restart() } },
            }
        }
    }
}

#[component]
fn ShowWaitingList(items: Vec<WaitingItem>, on_change: EventHandler<()>) -> Element {
    let is_empty = items.is_empty();
    let detail = if is_empty {
        "kilat shows it here when a post waits for you"
    } else {
        "Each one goes away when it is solved"
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "{format_waiting_title(items.len())}" }
            p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
        }
        for (index, item) in items.into_iter().enumerate() {
            ShowWaitingItem { key: "{item.title}{index}", item, is_first: index == 0, on_change }
        }
        if is_empty {
            Link { to: Route::Publish {}, class: SECOND, "See your week" }
        }
    }
}
