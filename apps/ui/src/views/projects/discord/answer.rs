use dioxus::prelude::*;

use crate::api::discord_calls::load_discord;
use crate::api::discord_calls::set_answered;
use crate::api::discord_calls::DiscordRequest;
use crate::api::session::use_api;
use crate::api::word_store::build_answer_key;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::layout::use_last_page;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::projects::discord::request_card::ShowQuote;
use crate::views::projects::discord::words::format_place;
use crate::views::projects::discord::words::get_server_name;
use crate::views::publish::open_site;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;

const FIELD: &str = "discord-answer";
const QUIET: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";
const EMPTY: &str = "Write your answer first";
const COPY_FAILED: &str = "kilat could not copy your answer";
const COPY_BY_HAND: &str = "Copy the words in the box, then open Discord.";

#[component]
pub fn ShowAnswer(id: String, request: String) -> Element {
    let answer = use_api(load_discord);
    let found = answer.read().clone();
    let back = Route::ProjectRequests { id };
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            ShowBackLink { to: back.clone(), label: "Requests" }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(view)) => match view.requests.into_iter().find(|row| row.id == request) {
                    Some(request) => rsx! { ShowAnswerForm { request, back } },
                    None => rsx! {
                        h1 { class: TITLE, "This request is not here" }
                        p { class: QUIET, "You deleted it, or kilat deleted it after {view.kept_days} days" }
                    },
                },
            }
        }
    }
}

fn use_stored_words(id: &str) -> Signal<String> {
    let key = use_hook(|| build_answer_key(id));
    let mut text = use_signal(String::new);
    use_future(move || {
        let key = key.clone();
        async move {
            let stored = load_words::<String>(&key).await.unwrap_or_default();
            if text.peek().is_empty() {
                text.set(stored);
            }
        }
    });
    text
}

#[component]
fn ShowWholeRequest(request: DiscordRequest) -> Element {
    rsx! {
        div { class: "flex flex-col gap-3 rounded-2xl bg-card p-5 [overflow-wrap:anywhere]",
            div { class: "flex flex-col gap-0.5",
                h2 { class: "text-base font-semibold leading-6 text-foreground", "{get_server_name(&request)}" }
                p { class: QUIET, "{format_place(&request)}" }
            }
            ShowQuote { request: request.clone() }
            a { href: "{request.link}", target: "_blank", rel: "noopener noreferrer", class: "inline-flex min-h-11 w-fit items-center text-base font-semibold text-foreground hover:underline", "Open in Discord" }
        }
    }
}

#[component]
fn ShowAnswerField(id: String, text: Signal<String>) -> Element {
    let key = build_answer_key(&id);
    let set_text = move |event: FormEvent| {
        text.set(event.value());
        save_words(&key, &event.value());
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            label { r#for: FIELD, class: "text-base font-semibold text-foreground", "Your answer" }
            textarea { id: FIELD, class: "min-h-42 w-full rounded-lg border border-foreground/40 bg-card px-4 py-3 text-base leading-6 text-foreground outline-none focus:border-primary", maxlength: 2000, aria_describedby: "discord-advice", value: "{text}", oninput: set_text }
            p { id: "discord-advice", class: QUIET, "Help first, and say that it is your shop" }
        }
    }
}

#[component]
fn ShowAnswerForm(request: DiscordRequest, back: Route) -> Element {
    let (attempt, toasts, last_page) = (use_attempt(), use_toasts(), use_last_page());
    let text = use_stored_words(&request.id);
    let request_id = request.id.clone();
    let (id, link) = (request.id.clone(), request.link.clone());
    let send = move |event: FormEvent| {
        event.prevent_default();
        let (id, link, back) = (id.clone(), link.clone(), back.clone());
        attempt.start(async move {
            let words = text.peek().trim().to_string();
            if words.is_empty() {
                return Err(Problem::build(EMPTY, ""));
            }
            let opened = open_site(&words, &[], &link).await;
            if !opened.is_copied {
                return Err(Problem::build(COPY_FAILED, COPY_BY_HAND));
            }
            set_answered(&id).await?;
            delete_words(&build_answer_key(&id));
            toasts.show(
                IconName::CircleCheck,
                "Your answer is copied. Paste it in Discord",
            );
            last_page.open_last(back);
            Ok(())
        });
    };
    rsx! {
        h1 { class: TITLE, "Answer this request" }
        ShowWholeRequest { request }
        form { class: "flex flex-col gap-4", onsubmit: send,
            ShowAnswerField { id: request_id, text }
            ShowProblemBox { attempt }
            button { r#type: "submit", class: MAIN, disabled: attempt.is_running(), "Copy it and open Discord" }
            p { class: QUIET, "You paste it there. kilat sends nothing" }
        }
    }
}
