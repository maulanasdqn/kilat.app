use dioxus::prelude::*;

use crate::api::allowance_types::WriteStop;
use crate::api::idea_calls::start_waiting;
use crate::api::idea_types::BatchWait;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::plan::WRITING;
use crate::views::week::writing_words::format_wait_line;
use crate::views::week::writing_words::format_wait_title;
use crate::views::week::writing_words::format_write_label;

const BUTTON: &str = "inline-flex min-h-12 w-full cursor-pointer items-center justify-center \
    rounded-lg border border-foreground/40 px-4 text-base font-semibold text-foreground \
    hover:bg-background/60 disabled:cursor-not-allowed disabled:opacity-60";

#[component]
pub fn ShowCreditCard(wait: BatchWait, has_title: bool, on_change: EventHandler<()>) -> Element {
    rsx! {
        section { class: "flex flex-col gap-3 rounded-lg bg-muted p-4", aria_label: "Posts that wait",
            div { class: "flex flex-col",
                if has_title {
                    h2 { class: "text-[1.0625rem] font-semibold leading-7 text-foreground", "{format_wait_title(wait.count)}" }
                }
                p { class: "break-words text-[0.9375rem] leading-6 text-foreground/80", "{format_wait_line(&wait)}" }
            }
            if wait.open > 0 {
                ShowWriteButton { label: format_write_label(&wait), on_change }
            } else if wait.owner.is_none() && wait.can_add {
                ShowCreditLink { wait }
            }
        }
    }
}

#[component]
fn ShowCreditLink(wait: BatchWait) -> Element {
    if wait.has_open_bill {
        return rsx! {
            Link { to: Route::LateBillPage {}, class: BUTTON, "See the bill" }
        };
    }
    let is_over = matches!(wait.stop, Some(WriteStop::TrialOver | WriteStop::PlanOver));
    let page = Route::EmptyCredits {
        posts: wait.count + wait.cards,
        post: WRITING.to_string(),
    };
    rsx! {
        Link { to: page, class: BUTTON, if is_over { "Choose a plan" } else { "Get more credits" } }
    }
}

#[component]
fn ShowWriteButton(label: String, on_change: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let start = move |_| {
        attempt.start(async move {
            start_waiting().await.map_err(Problem::from)?;
            on_change.call(());
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        button { r#type: "button", class: BUTTON, disabled: attempt.is_running(), onclick: start, "{label}" }
    }
}
