use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::idea_calls::load_batch;
use crate::api::idea_calls::save_batch_seen;
use crate::api::idea_types::PostBatch;
use crate::api::idea_types::RowState;
use crate::browser::is_tab_open;
use crate::browser::wait_for_millis;
use crate::browser::wait_for_tab;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::week::credit_card::ShowCreditCard;
use crate::views::week::writing_row::ShowWritingRow;
use crate::views::week::writing_words::format_batch_detail;
use crate::views::week::writing_words::format_batch_title;
use crate::views::week::writing_words::format_read_label;

const POLL_MILLIS: u32 = 3_000;
type FoundBatch = Signal<Option<Result<Option<PostBatch>, ApiError>>>;

async fn update_batch(mut found: FoundBatch) -> bool {
    if is_tab_open().await {
        let _ = save_batch_seen().await;
    }
    let answer = load_batch().await;
    let is_running = matches!(&answer, Ok(Some(batch)) if batch.is_running);
    let has_old = matches!(&*found.peek(), Some(Ok(_)));
    if answer.is_ok() || !has_old {
        found.set(Some(answer));
        return is_running;
    }
    true
}

fn use_batch() -> (FoundBatch, Signal<i32>) {
    let found: FoundBatch = use_signal(|| None);
    let turn = use_signal(|| 0);
    use_resource(move || {
        turn();
        async move {
            while update_batch(found).await {
                wait_for_millis(POLL_MILLIS).await;
            }
            update_batch(found).await;
        }
    });
    use_future(move || async move {
        loop {
            wait_for_tab().await;
            update_batch(found).await;
        }
    });
    (found, turn)
}

const MAIN_BAR: &str = "sticky bottom-0 z-20 -mx-4 flex flex-col border-t border-border \
    bg-background px-4 py-3 sm:mx-0 sm:px-0 flat:static flat:border-0 flat:py-0";

#[component]
pub fn ShowWeekWriting() -> Element {
    let (found, mut turn) = use_batch();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-1 flex-col gap-5",
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            match found() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(None)) => rsx! { ShowEmptyBatch {} },
                Some(Ok(Some(batch))) => rsx! { ShowBatch { batch, on_change: move |()| turn += 1 } },
            }
        }
    }
}

#[component]
fn ShowEmptyBatch() -> Element {
    rsx! {
        h1 { class: TITLE, "kilat has no posts for your week yet" }
        Link { to: Route::WeekIdeas {}, class: MAIN, "See ideas for your week" }
    }
}

#[component]
fn ShowBatch(batch: PostBatch, on_change: EventHandler<()>) -> Element {
    let label = format_read_label(&batch);
    let can_retry = !batch.is_running;
    let mut rows = batch.rows.clone();
    rows.retain(|row| batch.is_running || row.state != RowState::Waiting);
    rsx! {
        div { class: "flex flex-col gap-1", role: "status",
            h1 { class: TITLE, "{format_batch_title(&batch)}" }
            if let Some(detail) = format_batch_detail(&batch) {
                p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
            }
        }
        if !rows.is_empty() {
            ul { class: "flex flex-col divide-y divide-border border-y border-border",
                for row in rows {
                    ShowWritingRow { key: "{row.place}", row, can_retry, on_change }
                }
            }
        }
        if let Some(wait) = batch.wait.clone().filter(|_| !batch.is_running) {
            ShowCreditCard { has_title: wait.count < batch.rows.len(), wait, on_change }
        }
        div { class: "flex-1" }
        if let Some(label) = label {
            div { class: MAIN_BAR,
                Link { to: Route::Review {}, class: MAIN, "{label}" }
            }
        } else if !batch.is_running {
            Link { to: Route::Publish {}, class: SECOND, "See your week" }
        }
    }
}
