use dioxus::prelude::*;

use crate::api::credit_types::LateBill;
use crate::api::session::use_api;
use crate::api::session::use_session;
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
use crate::views::waiting::work::use_work;
use crate::views::waiting::work::ShowWork;

#[component]
pub fn ShowWaiting() -> Element {
    let can_write = use_session().can_write();
    let mut waiting = use_api(move || async move {
        if can_write {
            return load_waiting().await;
        }
        Ok(Vec::new())
    });
    let work = use_work();
    use_future(move || async move {
        loop {
            wait_for_return().await;
            waiting.restart();
        }
    });
    let answer = waiting.read().clone();
    let cards = work.read().clone();
    let bill = use_open_bill();
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-6",
            ShowBackLink { to: Route::Dashboard {}, label: "Home" }
            match (answer, cards) {
                (Some(Err(error)), _) | (_, Some(Err(error))) => rsx! { ShowErrorText { error } },
                (Some(Ok(rows)), Some(Ok(cards))) => rsx! {
                    ShowWaitingList { bill: bill(), items: list_waiting_items(&rows), has_cards: !cards.is_empty(), on_change: move |()| waiting.restart() }
                    ShowWork { work: cards, answer: work }
                },
                _ => rsx! { ShowLoadingRows {} },
            }
        }
    }
}

#[component]
fn ShowWaitingList(
    bill: Option<LateBill>,
    items: Vec<WaitingItem>,
    has_cards: bool,
    on_change: EventHandler<()>,
) -> Element {
    let count = items.len() + usize::from(bill.is_some());
    let is_empty = count == 0 && !has_cards;
    let title = if has_cards {
        "What needs you".to_string()
    } else {
        format_waiting_title(count)
    };
    let has_bill = bill.is_some();
    let detail = if is_empty {
        "kilat shows it here when a post or a card waits for you"
    } else {
        "Each one goes away when it is solved"
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "{title}" }
            if !has_cards {
                p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
            }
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
