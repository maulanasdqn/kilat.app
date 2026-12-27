use dioxus::prelude::*;

use crate::api::credit_types::LateBill;
use crate::api::session::use_api;
use crate::api::waiting_types::load_waiting;
use crate::browser::wait_for_return;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::use_open_bill;
use crate::views::plan::ShowBillCard;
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
    let bill = use_open_bill();
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-6",
            ShowBackLink { to: Route::Dashboard {}, label: "Home" }
            match answer {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(rows)) => rsx! { ShowWaitingList { bill: bill(), items: list_waiting_items(&rows), on_change: move |()| waiting.restart() } },
            }
        }
    }
}

#[component]
fn ShowWaitingList(
    bill: Option<LateBill>,
    items: Vec<WaitingItem>,
    on_change: EventHandler<()>,
) -> Element {
    let count = items.len() + usize::from(bill.is_some());
    let is_empty = count == 0;
    let has_bill = bill.is_some();
    let detail = if is_empty {
        "kilat shows it here when a post waits for you"
    } else {
        "Each one goes away when it is solved"
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "{format_waiting_title(count)}" }
            p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
        }
        if let Some(bill) = bill {
            ShowBillCard { bill }
        }
        for (index, item) in items.into_iter().enumerate() {
            ShowWaitingItem { key: "{item.title}{index}", item, is_first: index == 0 && !has_bill, on_change }
        }
        if is_empty {
            Link { to: Route::Publish {}, class: SECOND, "See your week" }
        }
    }
}
