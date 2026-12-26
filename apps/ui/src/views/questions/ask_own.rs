use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::question_types::OwnLook;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;
use crate::views::account::fields::FIELD;
use crate::views::load_state::ShowErrorText;
use crate::views::questions::hide_button::LIST_TITLE;
use crate::views::questions::look_card::LOOK_TITLE;
use crate::views::questions::own_words::format_look_action;
use crate::views::questions::own_words::format_look_price;

pub const OWN_FIELD: &str = "own-question";
const WAIT_FOR_LIST: u32 = 700;
pub const ROW: &str =
    "flex min-h-14 w-full cursor-pointer items-center justify-between gap-4 py-2 \
    text-left text-base hover:bg-muted/40";
const MAIN: &str =
    "h-12 shrink-0 cursor-pointer rounded-lg bg-primary px-5 text-base font-semibold \
    text-primary-foreground hover:bg-primary/85 disabled:opacity-60";

#[derive(serde::Serialize)]
struct LookRequest {
    text: String,
}

#[derive(Clone, Copy, PartialEq)]
pub struct QuestionControls {
    pub search: Signal<String>,
    pub version: Signal<u32>,
    pub text: Signal<String>,
}

#[derive(Clone, Copy, PartialEq)]
struct OwnAsk {
    controls: QuestionControls,
    is_running: Signal<bool>,
    error: Signal<Option<ApiError>>,
}

fn use_own_ask(controls: QuestionControls) -> OwnAsk {
    OwnAsk {
        controls,
        is_running: use_signal(|| false),
        error: use_signal(|| None),
    }
}

async fn show_look() {
    wait_for_millis(WAIT_FOR_LIST).await;
    move_to_field(LIST_TITLE);
    move_to_field(LOOK_TITLE);
}

impl OwnAsk {
    fn start(mut self, text: &str) {
        let text = text.trim().to_string();
        if text.is_empty() {
            move_to_field(OWN_FIELD);
            return;
        }
        if *self.is_running.peek() {
            return;
        }
        self.is_running.set(true);
        self.error.set(None);
        spawn(async move {
            let body = LookRequest { text };
            let answer = send_quiet("/questions/looks", &body).await;
            self.is_running.set(false);
            match answer {
                Ok(()) => {
                    self.controls.text.set(String::new());
                    self.controls.search.set(body.text);
                    self.controls.version += 1;
                    spawn_forever(show_look());
                }
                Err(error) => self.error.set(Some(error)),
            }
        });
    }
}

#[component]
pub fn ShowLookButton(controls: QuestionControls, credits: Option<i64>) -> Element {
    let ask = use_own_ask(controls);
    let label = format_look_action(credits);
    rsx! {
        div { class: "flex flex-col gap-3",
            button { r#type: "button", class: "{MAIN} self-start", disabled: (ask.is_running)(), onclick: move |_| ask.start(&controls.search.peek()), "{label}" }
            if let Some(error) = (ask.error)() {
                ShowErrorText { error, can_load: false }
            }
        }
    }
}

#[component]
pub fn ShowAskOwn(controls: QuestionControls, credits: Option<i64>, own: Vec<OwnLook>) -> Element {
    let ask = use_own_ask(controls);
    let mut text = controls.text;
    let price = format_look_price(credits);
    let start = move |event: FormEvent| {
        event.prevent_default();
        ask.start(&text.peek());
    };
    rsx! {
        section { class: "flex flex-col gap-4 border-t border-border pt-6",
            form { class: "flex flex-col gap-3", novalidate: true, onsubmit: start,
                label { r#for: OWN_FIELD, class: "text-lg font-bold leading-7 text-foreground", "Look into something else" }
                div { class: "flex flex-wrap gap-2",
                    input { id: OWN_FIELD, r#type: "text", maxlength: 100, class: "{FIELD} min-w-0 flex-[1_1_14rem] placeholder:text-muted-foreground", placeholder: "Do people want a subscription?", value: "{text}", aria_describedby: "own-question-price",
                        oninput: move |event| text.set(event.value())
                    }
                    button { r#type: "submit", class: MAIN, disabled: (ask.is_running)(), "Find out" }
                }
                p { id: "own-question-price", class: "text-[0.9375rem] leading-6 text-muted-foreground", "{price}" }
                if let Some(error) = (ask.error)() {
                    ShowErrorText { error, can_load: false }
                }
            }
            if !own.is_empty() {
                ShowAskedList { own, search: controls.search }
            }
        }
    }
}

#[component]
fn ShowAskedList(own: Vec<OwnLook>, mut search: Signal<String>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-2",
            h2 { class: "text-base font-semibold leading-6 text-foreground", "You asked before" }
            ul { class: "divide-y divide-border border-y border-border",
                for look in own {
                    li { key: "{look.text}",
                        button { r#type: "button", class: ROW, onclick: {
                                let text = look.text.clone();
                                move |_| search.set(text.clone())
                            },
                            span { class: "min-w-0 font-semibold text-foreground [overflow-wrap:anywhere]", "{look.text}" }
                            span { class: "shrink-0 text-muted-foreground", "{look.format_state()}" }
                        }
                    }
                }
            }
        }
    }
}
