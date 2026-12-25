use dioxus::prelude::*;

use crate::api::idea_calls::start_row;
use crate::api::idea_types::BatchRow;
use crate::api::idea_types::RowState;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::ShowPostPicture;
use crate::views::week::writing_words::format_row_line;

const NAME: &str = "line-clamp-3 break-words text-base font-semibold leading-6 text-foreground";

#[component]
pub fn ShowWritingRow(row: BatchRow, can_retry: bool, on_change: EventHandler<()>) -> Element {
    let is_failed = row.state == RowState::Failed;
    let link = row.post_id.clone().filter(|_| row.state == RowState::Ready);
    let tone = if is_failed {
        "text-warning"
    } else {
        "text-muted-foreground"
    };
    let badge = if row.is_planned { "Planned" } else { "Ready" };
    rsx! {
        li { class: "relative flex flex-col gap-3 py-3",
            div { class: "flex items-center gap-4",
                ShowPostPicture { image: row.image_source(), class: "size-14" }
                div { class: "min-w-0 flex-1",
                    if let Some(id) = link.clone() {
                        Link { to: Route::PostPage { id }, class: "{NAME} outline-none after:absolute after:inset-0 after:rounded-lg hover:underline focus-visible:after:ring-2 focus-visible:after:ring-ring", "{row.title}" }
                    } else {
                        p { class: NAME, "{row.title}" }
                    }
                    p { class: "break-words text-[0.9375rem] leading-6 {tone}", "{format_row_line(&row)}" }
                }
                if link.is_some() {
                    span { class: "shrink-0 text-[0.9375rem] font-semibold leading-6 text-brand", "{badge}" }
                }
            }
            if is_failed && can_retry {
                ShowRetryButton { place: row.place, title: row.title, on_change }
            }
        }
    }
}

#[component]
fn ShowRetryButton(place: usize, title: String, on_change: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let start = move |_| {
        attempt.start(async move {
            start_row(place).await.map_err(Problem::from)?;
            on_change.call(());
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        button { r#type: "button", class: "min-h-11 w-full cursor-pointer rounded-lg border border-foreground/40 px-4 text-base font-semibold text-foreground hover:bg-muted disabled:cursor-not-allowed disabled:opacity-60", aria_label: "Try again: {title}", disabled: attempt.is_running(), onclick: start, "Try again" }
    }
}
