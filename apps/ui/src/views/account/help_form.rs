use dioxus::prelude::*;

use crate::api::client::fetch_json;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::api::work_calls::send_help;
use crate::api::work_calls::HelpRequest;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::help_words::find_post_id;
use crate::views::account::help_words::format_help_note;
use crate::views::account::help_words::MISSING_TEXT;
use crate::views::publish::MAIN;

const SMALL: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";
const AREA: &str = "min-h-28 w-full rounded-lg border border-foreground/40 bg-card px-4 py-3 \
    text-base leading-6 text-foreground outline-none placeholder:text-muted-foreground \
    focus:border-primary";

#[component]
pub fn ShowHelpForm(
    from: String,
    email: String,
    support: String,
    on_sent: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let mut text = use_signal(String::new);
    let note = format_help_note(&from);
    let post = find_post_id(&from);
    let start = move |event: FormEvent| {
        event.prevent_default();
        let from = from.clone();
        attempt.start(async move {
            if text.peek().trim().is_empty() {
                return Err(Problem::build(MISSING_TEXT, ""));
            }
            send_help(&HelpRequest::build(text(), &from)).await?;
            on_sent.call(());
            Ok(())
        });
    };
    rsx! {
        form { method: "post", class: "mt-8 flex flex-col gap-4", onsubmit: start,
            h2 { class: "text-xl font-bold text-foreground", "Or write to us" }
            for id in post {
                ShowPostCard { key: "{id}", id: id.clone() }
            }
            textarea { id: "help-text", class: AREA, aria_label: "Your message", placeholder: "What happened, and what did you want to do?", maxlength: 2000, value: "{text}", oninput: move |event| { text.set(event.value()); attempt.close_problem(); } }
            ShowProblemBox { attempt, action: rsx! {
                p { class: "mt-1 text-sm", "You can also write to {support}" }
            } }
            button { r#type: "submit", class: "{MAIN} sm:w-40 sm:self-end", disabled: attempt.is_running(), "Send" }
            div { class: "flex flex-col gap-1 break-words",
                p { class: SMALL, "A person reads it, and answers to {email}" }
                p { class: SMALL, "{note}" }
            }
        }
    }
}

#[component]
fn ShowPostCard(id: String) -> Element {
    let pages = use_navigator();
    let answer = use_api(move || {
        let path = format!("/posts/{id}");
        async move { fetch_json::<Post>(&path).await }
    });
    let found = answer.read().clone();
    let Some(Ok(post)) = found else {
        return rsx! {};
    };
    let title = Some(post.words.first_line).filter(|line| !line.is_empty());
    let title = title.unwrap_or(post.product.title);
    let problem = post.problem.unwrap_or_default();
    rsx! {
        div { class: "flex items-center justify-between gap-4 rounded-lg bg-muted p-4",
            div { class: "flex min-w-0 flex-col",
                p { class: "break-words text-base font-semibold leading-6 text-foreground", "{title}" }
                if !problem.is_empty() {
                    p { class: SMALL, "{problem}" }
                }
            }
            button { r#type: "button", class: "min-h-11 shrink-0 cursor-pointer text-base font-semibold text-foreground underline underline-offset-4", aria_label: "Remove this post from the message", onclick: move |_| { pages.replace(Route::Help { from: String::new() }); }, "Remove" }
        }
    }
}
