use dioxus::prelude::*;

use crate::ui::long_press::ShowLongPress;

use crate::api::post_calls::delete_post;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::focus::move_to_shown;

const HALF: &str = "h-13 flex-1 cursor-pointer rounded-lg border border-foreground/40 text-base \
    font-semibold text-foreground hover:bg-muted disabled:opacity-60";

const QUESTION: &str = "delete-question";
const DELETE: &str = "delete-post";

#[component]
fn ShowPostLinks(from: String, noun: &'static str, on_start: EventHandler<()>) -> Element {
    rsx! {
        button { "data-focus": DELETE, r#type: "button", class: "{TEXT_LINK} text-muted-foreground", onclick: move |_| on_start.call(()), "Delete this {noun}" }
        Link { to: Route::Help { from }, class: "{TEXT_LINK} text-muted-foreground lg:hidden", "Get help" }
    }
}

#[component]
fn ShowDeleteQuestion(
    noun: &'static str,
    attempt: Attempt,
    on_start: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex flex-col gap-3 rounded-lg bg-muted p-5", onmounted: |_| move_to_field(QUESTION),
            p { id: QUESTION, tabindex: "-1", class: "outline-none text-base leading-6 text-foreground", "Delete this {noun}? You cannot bring it back" }
            ShowProblemBox { attempt }
            div { class: "flex gap-3",
                ShowLongPress { label: "Delete", class: "{HALF} rounded-md px-3", disabled: attempt.is_running(), on_done: move |()| on_start.call(()) }
                button { r#type: "button", class: HALF, onclick: move |_| on_cancel.call(()), "Cancel" }
            }
        }
    }
}

#[component]
pub fn ShowDeletePost(
    id: String,
    #[props(default = "post")] noun: &'static str,
    on_delete: Option<EventHandler<()>>,
) -> Element {
    let attempt = use_attempt();
    let pages = use_navigator();
    let mut is_sure = use_signal(|| false);
    let from = format!("/create/posts/{id}");
    let start = move |()| {
        let id = id.clone();
        attempt.start(async move {
            delete_post(&id).await?;
            if let Some(on_delete) = on_delete {
                on_delete.call(());
            } else {
                pages.replace(Route::Create {});
            }
            Ok(())
        });
    };
    let on_cancel = move |()| {
        is_sure.set(false);
        spawn(async {
            wait_for_millis(80).await;
            move_to_shown(DELETE);
        });
    };
    if !is_sure() {
        return rsx! {
            ShowPostLinks { from, noun, on_start: move |()| is_sure.set(true) }
        };
    }
    rsx! {
        ShowDeleteQuestion { noun, attempt, on_start: start, on_cancel }
    }
}
