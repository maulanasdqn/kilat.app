use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::list_memory::open_list_place;
use crate::ui::list_memory::save_list_place;
use crate::ui::list_memory::ListPlace;
use crate::ui::segmented::SegmentOption;
use crate::ui::segmented::ShowSegmented;

pub const ALL_SOURCES: &str = "all";
pub const LIST_PER_PAGE: i64 = 25;

#[derive(Clone, Copy, PartialEq)]
pub struct ListControls {
    pub source: Signal<String>,
    pub search: Signal<String>,
    pub page: Signal<i64>,
    pub extra: Signal<String>,
    pub key: Signal<String>,
}

impl ListControls {
    fn save_place(self) {
        let place = ListPlace {
            view: (self.source)(),
            search: (self.search)(),
            page: (self.page)(),
        };
        save_list_place(&(self.key)(), place);
    }

    pub fn set_view(mut self, view: String) {
        self.source.set(view);
        self.page.set(1);
    }

    pub fn set_extra(mut self, extra: String) {
        self.extra.set(extra);
        self.page.set(1);
    }

    pub fn set_page(mut self, page: i64) {
        self.page.set(page);
    }
}

pub type ViewReader = fn(&str) -> String;

pub struct ListRequest<'a> {
    pub base: &'a str,
    pub view: &'a str,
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
    if !request.view.is_empty() {
        parts.push(request.view.to_string());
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

pub fn build_source_view(source: &str) -> String {
    if source == ALL_SOURCES {
        return String::new();
    }
    format!("source={}", encode_query_value(source))
}

pub fn build_sort_view(sort: &str) -> String {
    format!("sort={}", encode_query_value(sort))
}

pub fn use_extra_controls(initial: &'static str, extra: String) -> ListControls {
    ListControls {
        source: use_signal(|| initial.to_string()),
        search: use_signal(String::new),
        page: use_signal(|| 1_i64),
        extra: use_signal(|| extra),
        key: use_signal(String::new),
    }
}

pub fn use_shown_place(key: &str) -> Option<ListPlace> {
    use_hook(|| open_list_place(key))
}

pub fn use_saved_place(controls: ListControls) {
    use_effect(move || controls.save_place());
}

pub fn use_saved_controls(initial: &'static str, extra: String, address: String) -> ListControls {
    let place = use_shown_place(&address);
    let mut controls = use_extra_controls(initial, extra);
    use_hook(|| {
        controls.key.set(address);
        if let Some(place) = place {
            controls.source.set(place.view);
            controls.search.set(place.search);
            controls.page.set(place.page);
        }
    });
    use_saved_place(controls);
    controls
}

pub fn build_controls_path(base: &str, read_view: ViewReader, controls: &ListControls) -> String {
    build_list_path(&ListRequest {
        base,
        view: &read_view(&(controls.source)()),
        search: &(controls.search)(),
        page: (controls.page)(),
        extra: &(controls.extra)(),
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
pub fn ShowViewBar(options: Vec<SegmentOption>, controls: ListControls) -> Element {
    rsx! {
        div { class: "overflow-x-auto border-b border-border p-4 [scrollbar-width:none]",
            ShowSegmented { options, selected: (controls.source)(), on_select: move |view| controls.set_view(view) }
        }
    }
}

#[component]
pub fn ShowListToolbar(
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
            ShowSegmented { options, selected: source(), on_select: move |value| { source.set(value); page.set(1); } }
            label { class: "flex h-11 items-center gap-2 rounded-md border border-border bg-background/60 px-3 text-base transition-colors focus-within:border-primary/50 lg:w-80",
                if is_loading {
                    ShowIcon { name: IconName::Loader, class: "animate-spin text-muted-foreground" }
                } else {
                    ShowIcon { name: IconName::Search, class: "text-muted-foreground" }
                }
                input { class: "w-full bg-transparent outline-none placeholder:text-muted-foreground", placeholder, value: "{search}", oninput: move |event| { search.set(event.value()); page.set(1); } }
            }
        }
    }
}

#[cfg(test)]
#[path = "paged_list_tests.rs"]
mod tests;
