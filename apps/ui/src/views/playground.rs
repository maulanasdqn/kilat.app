use dioxus::prelude::*;

use crate::browser::copy_to_clipboard;
use crate::browser::wait_for_millis;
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

const SAMPLE_DELAY_MILLIS: u32 = 900;

fn build_sample_response(url: &str, has_screenshot: bool) -> String {
    format!("{{\n  \"url\": \"{url}\",\n  \"status\": 200,\n  \"title\": \"Sample page\",\n  \"screenshot\": {has_screenshot},\n  \"extract\": {{ \".title\": \"Sample page\" }}\n}}")
}

fn build_curl_command(url: &str, has_screenshot: bool) -> String {
    format!("curl -X POST https://api.kilat.app/api/v1/scrape \\\n  -H \"X-Api-Key: $KILAT_KEY\" \\\n  -H \"Content-Type: application/json\" \\\n  -d '{{\"url\": \"{url}\", \"screenshot\": {has_screenshot}}}'")
}

#[component]
pub fn Playground() -> Element {
    let toasts = use_toasts();
    let mut url = use_signal(|| "https://example.com".to_string());
    let mut has_screenshot = use_signal(|| true);
    let mut is_running = use_signal(|| false);
    let mut response = use_signal(|| Option::<String>::None);
    let mut run = move |(): ()| {
        if url().is_empty() || is_running() {
            return;
        }
        is_running.set(true);
        spawn(async move {
            wait_for_millis(SAMPLE_DELAY_MILLIS).await;
            response.set(Some(build_sample_response(&url(), has_screenshot())));
            is_running.set(false);
            toasts.show(IconName::CircleCheck, "The sample scrape finished.");
        });
    };
    let run_icon = if is_running() {
        IconName::Loader
    } else {
        IconName::Play
    };
    let spin = if is_running() {
        "animate-spin"
    } else {
        "fill-current"
    };
    rsx! {
        PageHeader { title: "Playground", description: "Try a scrape request. In demo mode the response is a sample." }
        Card {
            CardContent { class: "space-y-4 pt-5",
                div { class: "flex flex-col gap-3 sm:flex-row",
                    label { class: "flex h-11 flex-1 items-center gap-2 rounded-md border border-border bg-background/60 px-3 focus-within:border-primary/50 focus-within:ring-2 focus-within:ring-primary/20",
                        Icon { name: IconName::Globe, class: "text-muted-foreground" }
                        input {
                            class: "w-full bg-transparent text-sm outline-none",
                            value: "{url}",
                            placeholder: "https://example.com",
                            oninput: move |event| url.set(event.value()),
                            onkeydown: move |event| if event.key() == Key::Enter { run(()) },
                        }
                    }
                    Button { class: "h-11 px-6", disabled: is_running(), onclick: move |_| run(()),
                        Icon { name: run_icon, class: "{spin}" }
                        if is_running() { "Running" } else { "Run" }
                    }
                }
                div { class: "flex items-center gap-3 text-sm text-muted-foreground",
                    Switch { is_on: has_screenshot(), on_toggle: move |is_on| has_screenshot.set(is_on) }
                    "Take a screenshot"
                }
            }
        }
        ResultPanel { response: response(), curl: build_curl_command(&url(), has_screenshot()) }
    }
}

#[component]
fn ResultPanel(response: Option<String>, curl: String) -> Element {
    let toasts = use_toasts();
    let mut tab = use_signal(|| "response".to_string());
    let options = vec![
        SegmentOption {
            value: "response".to_string(),
            label: "Response".to_string(),
        },
        SegmentOption {
            value: "curl".to_string(),
            label: "cURL".to_string(),
        },
    ];
    let shown = if tab() == "curl" {
        curl
    } else {
        response.unwrap_or_else(|| "Run a request to see the response.".to_string())
    };
    let copied = shown.clone();
    rsx! {
        Card { class: "overflow-hidden",
            CardHeader {
                Segmented { options, selected: tab(), on_select: move |value| tab.set(value) }
                button {
                    class: "inline-flex items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground",
                    onclick: move |_| {
                        copy_to_clipboard(&copied);
                        toasts.show(IconName::Copy, "Copied to the clipboard.");
                    },
                    Icon { name: IconName::Copy, class: "size-3.5" }
                    "Copy"
                }
            }
            pre { class: "mx-5 mb-5 overflow-x-auto rounded-md border border-border bg-background/80 p-4 font-mono text-xs leading-relaxed text-foreground",
                "{shown}"
            }
        }
    }
}
