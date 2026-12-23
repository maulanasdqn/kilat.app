use dioxus::prelude::*;
use serde::de::DeserializeOwned;

use crate::api::client::fetch_json;
use crate::api::client::ApiError;
use crate::api::client::ApiTarget;
use crate::api::session::use_session;
use crate::api::types::Page;
use crate::browser::scroll_main_to_top;
use crate::browser::wait_for_millis;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::Segmented;

pub const ALL_SOURCES: &str = "all";
pub const LIST_PER_PAGE: i64 = 25;
pub const SOURCE_KEY: &str = "source";
pub const RAW_KEY: &str = "";
const SEARCH_DELAY_MILLIS: u32 = 300;

#[derive(Clone, Copy, PartialEq)]
pub struct ListControls {
    pub source: Signal<String>,
    pub search: Signal<String>,
    pub page: Signal<i64>,
    pub extra: Signal<String>,
}

impl ListControls {
    pub fn set_extra(mut self, extra: String) {
        self.extra.set(extra);
        self.page.set(1);
    }

    pub fn set_page(mut self, page: i64) {
        self.page.set(page);
        scroll_main_to_top();
    }
}

pub struct ListRequest<'a> {
    pub base: &'a str,
    pub key: &'a str,
    pub source: &'a str,
    pub search: &'a str,
    pub page: i64,
    pub extra: &'a str,
}

pub fn encode_query_value(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

pub fn build_list_path(request: &ListRequest) -> String {
    let mut parts = vec![
        format!("page={}", request.page),
        format!("per_page={LIST_PER_PAGE}"),
    ];
    if request.key.is_empty() {
        parts.push(request.source.to_string());
    } else if request.source != ALL_SOURCES {
        parts.push(format!(
            "{}={}",
            request.key,
            encode_query_value(request.source)
        ));
    }
    let search = request.search.trim();
    if !search.is_empty() {
        parts.push(format!("q={}", encode_query_value(search)));
    }
    if !request.extra.is_empty() {
        parts.push(request.extra.to_string());
    }
    format!("{}?{}", request.base, parts.join("&"))
}

pub fn use_list_controls() -> ListControls {
    use_filter_controls(ALL_SOURCES)
}

pub fn use_filter_controls(initial: &'static str) -> ListControls {
    use_extra_controls(initial, String::new())
}

pub fn use_extra_controls(initial: &'static str, extra: String) -> ListControls {
    ListControls {
        source: use_signal(|| initial.to_string()),
        search: use_signal(String::new),
        page: use_signal(|| 1_i64),
        extra: use_signal(|| extra),
    }
}

pub fn use_paged_list<T>(
    base: &'static str,
    controls: ListControls,
) -> Resource<Result<Page<T>, ApiError>>
where
    T: DeserializeOwned + 'static,
{
    use_keyed_list(base.to_string(), SOURCE_KEY, controls)
}

pub fn use_keyed_list<T>(
    base: String,
    key: &'static str,
    controls: ListControls,
) -> Resource<Result<Page<T>, ApiError>>
where
    T: DeserializeOwned + 'static,
{
    let session = use_session();
    use_resource(move || {
        let loaded = (session.connection)();
        let search = (controls.search)();
        let path = build_list_path(&ListRequest {
            base: &base,
            key,
            source: &(controls.source)(),
            search: &search,
            page: (controls.page)(),
            extra: &(controls.extra)(),
        });
        async move {
            let Some(connection) = loaded else {
                return std::future::pending().await;
            };
            if !search.trim().is_empty() {
                wait_for_millis(SEARCH_DELAY_MILLIS).await;
            }
            fetch_json::<Page<T>>(ApiTarget::build_tenant_target(connection, &path)).await
        }
    })
}

pub fn build_options(filters: &[(&str, &str)]) -> Vec<SegmentOption> {
    filters
        .iter()
        .map(|(value, label)| SegmentOption {
            value: value.to_string(),
            label: label.to_string(),
        })
        .collect()
}

#[component]
pub fn ListToolbar(
    options: Vec<SegmentOption>,
    controls: ListControls,
    placeholder: &'static str,
    is_loading: bool,
) -> Element {
    let ListControls {
        mut source,
        mut search,
        mut page,
        ..
    } = controls;
    rsx! {
        div { class: "flex flex-col gap-3 border-b border-border p-4 lg:flex-row lg:items-center lg:justify-between",
            Segmented { options, selected: source(), on_select: move |value| { source.set(value); page.set(1); } }
            label { class: "flex h-9 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-sm transition-colors focus-within:border-primary/50 lg:w-80",
                if is_loading {
                    Icon { name: IconName::Loader, class: "animate-spin text-muted-foreground" }
                } else {
                    Icon { name: IconName::Search, class: "text-muted-foreground" }
                }
                input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder, value: "{search}", oninput: move |event| { search.set(event.value()); page.set(1); } }
            }
        }
    }
}

#[cfg(test)]
#[path = "paged_list_tests.rs"]
mod tests;
