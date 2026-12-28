use dioxus::prelude::*;

use crate::api::card_work::move_issue;
use crate::api::card_work::WorkCard;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::waiting::next_day::move_focus_later;
use crate::views::waiting::next_day::ShowNextDay;
use crate::views::waiting::next_day::LINK;

const UNDO_ID: &str = "undo-done";

#[component]
pub fn ShowAfterDone(card: WorkCard, on_close: EventHandler<()>) -> Element {
    if card.done_status_id.is_some() {
        return rsx! { ShowFinished { card, on_close } };
    }
    rsx! { ShowNextDay { card, on_close } }
}

#[component]
fn ShowFinished(card: WorkCard, on_close: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let title = card.title.clone();
    use_hook(|| move_focus_later(UNDO_ID));
    let undo = move |_| {
        let card = card.clone();
        attempt.start(async move {
            move_issue(&card, &card.status_id).await?;
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        div { role: "status", class: "flex flex-col rounded-lg bg-muted px-4 py-2",
            div { class: "flex items-center gap-3",
                p { class: "min-w-0 flex-1 text-base leading-6 text-foreground [overflow-wrap:anywhere]", "{title} is done" }
                button { id: UNDO_ID, r#type: "button", class: "{LINK} shrink-0", disabled: attempt.is_running(), onclick: undo, "Undo" }
            }
            ShowProblemBox { attempt }
        }
    }
}
