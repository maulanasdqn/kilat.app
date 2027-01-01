use dioxus::prelude::*;

use crate::views::publish::MAIN;

use super::company_row::list_websites;
use super::BODY;
use super::LINE;
use super::TITLE;

const FIELD_ID: &str = "many-websites";
const COUNT_ID: &str = "many-websites-count";
const MOST_WEBSITES: usize = 20;
const TEXT_SIZE: i64 = 5000;
const FIELD: &str = "h-48 w-full resize-none rounded-lg border border-muted-foreground/75 bg-card \
    px-4 py-3 text-base leading-6 text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";

fn format_count(count: usize) -> String {
    let line = format!("{count} of {MOST_WEBSITES} websites");
    match count.saturating_sub(MOST_WEBSITES) {
        0 => line,
        more => format!("{line}. Take away {more}"),
    }
}

#[component]
pub fn ShowWebsiteList(on_start: EventHandler<Vec<String>>) -> Element {
    let mut text = use_signal(String::new);
    let websites = list_websites(&text.read());
    let count = websites.len();
    let is_ready = (1..=MOST_WEBSITES).contains(&count);
    let start = move |event: FormEvent| {
        event.prevent_default();
        on_start.call(websites.clone());
    };
    rsx! {
        form { class: BODY, onsubmit: start,
            div { class: "flex flex-col gap-1",
                h2 { class: TITLE, "Add many companies" }
                p { class: LINE, "Paste their websites. kilat finds the name and the email address of each one" }
            }
            div { class: "flex flex-col gap-2",
                label { r#for: FIELD_ID, class: "text-[0.9375rem] font-semibold leading-[1.375rem] text-foreground", "One website on each line" }
                textarea { id: FIELD_ID, class: FIELD, inputmode: "url", autocomplete: "off", autocapitalize: "none", spellcheck: false, maxlength: TEXT_SIZE, aria_describedby: COUNT_ID, value: "{text}", oninput: move |event| text.set(event.value()) }
                p { id: COUNT_ID, class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", role: "status", "{format_count(count)}" }
            }
            button { r#type: "submit", class: MAIN, disabled: !is_ready, "Find these companies" }
        }
    }
}
