use dioxus::prelude::*;
use serde_json::Value;

use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::api::session::Session;
use crate::api::types::ScrapeRequest;
use crate::browser::copy_to_clipboard;
use crate::ui::button::Button;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::page_header::PageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::Segmented;
use crate::ui::switch::Switch;
use crate::ui::toast::use_toasts;
use crate::views::load_state::ErrorText;

const SCRAPE_PATH: &str = "/scrape?timeout_ms=60000";

fn build_curl_command(api_url: &str, request: &ScrapeRequest) -> String {
    let body = serde_json::to_string(request).unwrap_or_default();
    format!("curl -X POST {api_url}/api/v1{SCRAPE_PATH} \\\n  -H \"X-Api-Key: $KILAT_KEY\" \\\n  -H \"Content-Type: application/json\" \\\n  -d '{body}'")
}

fn find_screenshot(answer: &Value) -> Option<String> {
    answer
        .pointer("/result/screenshot_base64")
        .and_then(Value::as_str)
        .map(String::from)
}

fn build_shown_answer(answer: &Value) -> String {
    let mut shown = answer.clone();
    if let Some(image) = shown.pointer_mut("/result/screenshot_base64") {
        if image.is_string() {
            *image = Value::String("(shown above)".to_string());
        }
    }
    serde_json::to_string_pretty(&shown).unwrap_or_default()
}

#[derive(Clone, Copy, PartialEq)]
struct ScrapeState {
    url: Signal<String>,
    has_screenshot: Signal<bool>,
    is_running: Signal<bool>,
    outcome: Signal<Option<Result<Value, ApiError>>>,
}

fn start_scrape(mut state: ScrapeState, session: Session) {
    let url = (state.url)().trim().to_string();
    if url.is_empty() || (state.is_running)() {
        return;
    }
    state.is_running.set(true);
    state.outcome.set(None);
    let body = ScrapeRequest {
        url,
        screenshot: (state.has_screenshot)(),
    };
    spawn(async move {
        let answer = send_json(
            ApiTarget::build_tenant_target(session.current(), SCRAPE_PATH),
            &body,
        )
        .await;
        state.outcome.set(Some(answer));
        state.is_running.set(false);
    });
}

#[component]
pub fn Playground() -> Element {
    let state = ScrapeState {
        url: use_signal(|| "https://example.com".to_string()),
        has_screenshot: use_signal(|| true),
        is_running: use_signal(|| false),
        outcome: use_signal(|| None),
    };
    rsx! {
        PageHeader { title: "Playground", description: "Open one page in the cluster browser and see the raw result." }
        ScrapeForm { state }
        match (state.outcome)() {
            None => rsx! {},
            Some(Err(error)) => rsx! { ErrorText { error } },
            Some(Ok(answer)) => rsx! { AnswerPanel { answer } },
        }
    }
}

#[component]
fn ScrapeForm(state: ScrapeState) -> Element {
    let session = use_session();
    let ScrapeState {
        mut url,
        mut has_screenshot,
        is_running,
        ..
    } = state;
    let request = ScrapeRequest {
        url: url(),
        screenshot: has_screenshot(),
    };
    let curl = build_curl_command(session.current().api_url.trim_end_matches('/'), &request);
    rsx! {
        Card {
            CardContent { class: "space-y-4 pt-5",
                div { class: "flex flex-col gap-3 sm:flex-row",
                    label { class: "flex h-11 flex-1 items-center gap-2 rounded-md border border-border bg-background/60 px-3 focus-within:border-primary/50",
                        Icon { name: IconName::Globe, class: "text-muted-foreground" }
                        input { class: "w-full bg-transparent text-sm outline-none", value: "{url}", placeholder: "https://example.com", oninput: move |event| url.set(event.value()), onkeydown: move |event| if event.key() == Key::Enter { start_scrape(state, session) } }
                    }
                    Button { class: "h-11 px-6", disabled: is_running(), onclick: move |_| start_scrape(state, session),
                        if is_running() { Icon { name: IconName::Loader, class: "animate-spin" } "Running" } else { Icon { name: IconName::Play, class: "fill-current" } "Run" }
                    }
                }
                div { class: "flex items-center gap-3 text-sm text-muted-foreground",
                    Switch { is_on: has_screenshot(), on_toggle: move |is_on| has_screenshot.set(is_on) }
                    "Take a screenshot"
                }
                CodeBlock { title: "cURL", text: curl }
            }
        }
    }
}

#[component]
fn AnswerPanel(answer: Value) -> Element {
    let mut tab = use_signal(|| "response".to_string());
    let options = vec![
        SegmentOption {
            value: "response".to_string(),
            label: "Response".to_string(),
        },
        SegmentOption {
            value: "screenshot".to_string(),
            label: "Screenshot".to_string(),
        },
    ];
    let screenshot = find_screenshot(&answer);
    rsx! {
        Card { class: "overflow-hidden",
            CardHeader { Segmented { options, selected: tab(), on_select: move |value| tab.set(value) } }
            CardContent {
                if tab() == "screenshot" {
                    match screenshot {
                        Some(image) => rsx! { img { class: "w-full rounded-md border border-border", src: "data:image/png;base64,{image}", alt: "Screenshot of the page" } },
                        None => rsx! { p { class: "text-sm text-muted-foreground", "This result has no screenshot." } },
                    }
                } else {
                    CodeBlock { title: "JSON", text: build_shown_answer(&answer) }
                }
            }
        }
    }
}

#[component]
fn CodeBlock(title: &'static str, text: String) -> Element {
    let toasts = use_toasts();
    let copied = text.clone();
    rsx! {
        div { class: "relative",
            button {
                class: "absolute right-2 top-2 inline-flex items-center gap-1.5 rounded-md bg-card px-2 py-1 text-xs text-muted-foreground hover:text-foreground",
                onclick: move |_| {
                    copy_to_clipboard(&copied);
                    toasts.show(IconName::Copy, "Copied to the clipboard.");
                },
                Icon { name: IconName::Copy, class: "size-3.5" }
                "Copy {title}"
            }
            pre { class: "max-h-[32rem] overflow-auto rounded-md border border-border bg-background/80 p-4 pt-10 font-mono text-xs leading-relaxed", "{text}" }
        }
    }
}
