use dioxus::prelude::*;
use serde_json::Value;

use crate::api::client::send_json;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::api::session::Session;
use crate::api::types::ScrapeRequest;
use crate::ui::button::ShowButton;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::code_block::ShowCodeBlock;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::page_header::ShowPageHeader;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::ShowSegmented;
use crate::ui::switch::ShowSwitch;
use crate::views::html_viewer::ShowHtmlViewer;
use crate::views::load_state::ShowErrorText;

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

fn find_html(answer: &Value) -> Option<String> {
    answer
        .pointer("/result/html")
        .and_then(Value::as_str)
        .map(String::from)
}

fn replace_text(answer: &mut Value, pointer: &str, note: &str) {
    if let Some(field) = answer.pointer_mut(pointer) {
        if field.is_string() {
            *field = Value::String(note.to_string());
        }
    }
}

fn build_shown_answer(answer: &Value) -> String {
    let mut shown = answer.clone();
    replace_text(&mut shown, "/result/screenshot_base64", "(see the Screenshot tab)");
    replace_text(&mut shown, "/result/html", "(see the Raw HTML tab)");
    serde_json::to_string_pretty(&shown).unwrap_or_default()
}

fn build_tab_options() -> Vec<SegmentOption> {
    [("response", "Response"), ("html", "Raw HTML"), ("screenshot", "Screenshot")]
        .iter()
        .map(|(value, label)| SegmentOption {
            value: value.to_string(),
            label: label.to_string(),
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
struct ScrapeState {
    url: Signal<String>,
    has_screenshot: Signal<bool>,
    has_html: Signal<bool>,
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
        include_html: (state.has_html)(),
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
pub fn ShowPlayground() -> Element {
    let state = ScrapeState {
        url: use_signal(|| "https://example.com".to_string()),
        has_screenshot: use_signal(|| true),
        has_html: use_signal(|| true),
        is_running: use_signal(|| false),
        outcome: use_signal(|| None),
    };
    rsx! {
        ShowPageHeader { title: "Playground", description: "Open one page in the cluster browser and see the raw result." }
        ShowScrapeForm { state }
        match (state.outcome)() {
            None => rsx! {},
            Some(Err(error)) => rsx! { ShowErrorText { error } },
            Some(Ok(answer)) => rsx! { ShowAnswerPanel { answer } },
        }
    }
}

#[component]
fn ShowScrapeForm(state: ScrapeState) -> Element {
    let session = use_session();
    let ScrapeState {
        mut url,
        mut has_screenshot,
        mut has_html,
        is_running,
        ..
    } = state;
    let request = ScrapeRequest {
        url: url(),
        screenshot: has_screenshot(),
        include_html: has_html(),
    };
    let curl = build_curl_command(session.current().api_url.trim_end_matches('/'), &request);
    rsx! {
        ShowCard {
            ShowCardContent { class: "space-y-4 pt-5",
                div { class: "flex flex-col gap-3 sm:flex-row",
                    label { class: "flex h-11 flex-1 items-center gap-2 rounded-md border border-border bg-background/60 px-3 focus-within:border-primary/50",
                        ShowIcon { name: IconName::Globe, class: "text-muted-foreground" }
                        input { class: "w-full bg-transparent text-sm outline-none", value: "{url}", placeholder: "https://example.com", oninput: move |event| url.set(event.value()), onkeydown: move |event| if event.key() == Key::Enter { start_scrape(state, session) } }
                    }
                    ShowButton { class: "h-11 px-6", disabled: is_running(), onclick: move |_| start_scrape(state, session),
                        if is_running() { ShowIcon { name: IconName::Loader, class: "animate-spin" } "Running" } else { ShowIcon { name: IconName::Play, class: "fill-current" } "Run" }
                    }
                }
                div { class: "flex flex-wrap items-center gap-6 text-sm text-muted-foreground",
                    label { class: "flex items-center gap-3",
                        ShowSwitch { is_on: has_screenshot(), on_toggle: move |is_on| has_screenshot.set(is_on) }
                        "Take a screenshot"
                    }
                    label { class: "flex items-center gap-3",
                        ShowSwitch { is_on: has_html(), on_toggle: move |is_on| has_html.set(is_on) }
                        "Keep the raw HTML"
                    }
                }
                ShowCodeBlock { title: "cURL", text: curl }
            }
        }
    }
}

#[component]
fn ShowAnswerPanel(answer: Value) -> Element {
    let mut tab = use_signal(|| "response".to_string());
    let screenshot = find_screenshot(&answer);
    let html = find_html(&answer);
    rsx! {
        ShowCard { class: "motion-page overflow-hidden",
            ShowCardHeader { ShowSegmented { options: build_tab_options(), selected: tab(), on_select: move |value| tab.set(value) } }
            ShowCardContent {
                div { key: "{tab}", class: "motion-fade",
                match (tab().as_str(), screenshot, html) {
                    ("screenshot", Some(image), _) => rsx! { img { class: "w-full rounded-md border border-border", src: "data:image/png;base64,{image}", alt: "Screenshot of the page" } },
                    ("screenshot", None, _) => rsx! { p { class: "text-sm text-muted-foreground", "This result has no screenshot." } },
                    ("html", _, Some(html)) => rsx! { ShowHtmlViewer { html } },
                    ("html", _, None) => rsx! { p { class: "text-sm text-muted-foreground", "This result has no HTML. Turn on \"Keep the raw HTML\" and run again." } },
                    _ => rsx! { ShowCodeBlock { title: "JSON", text: build_shown_answer(&answer) } },
                }
                }
            }
        }
    }
}
