use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

pub const TRACK: &str =
    "-mx-1.5 flex snap-x gap-3 overflow-x-auto scroll-smooth px-1.5 pb-1 pt-2 [scrollbar-width:none]";
pub const PANEL: &str = "flex min-w-0 flex-col gap-3 rounded-2xl border border-border bg-card p-3";
const ARROW: &str =
    "grid size-8 cursor-pointer place-items-center rounded-full border border-border \
    text-foreground hover:bg-muted";
const TAB: &str =
    "inline-flex h-7 cursor-pointer items-center rounded-md px-2.5 text-xs font-medium";
const SCROLL_SHARE: f64 = 0.8;

fn scroll_track(id: &str, direction: f64) {
    let script = format!(
        "const t = document.getElementById('{id}'); if (t) t.scrollBy({{ left: t.clientWidth * {}, behavior: 'smooth' }});",
        direction * SCROLL_SHARE
    );
    document::eval(&script);
}

#[component]
pub fn ShowTrackArrows(id: String) -> Element {
    let back = id.clone();
    rsx! {
        div { class: "ml-auto flex items-center gap-2",
            button { r#type: "button", class: ARROW, aria_label: "Scroll back", onclick: move |_| scroll_track(&back, -1.0),
                ShowIcon { name: IconName::ChevronLeft, class: "size-4" }
            }
            button { r#type: "button", class: ARROW, aria_label: "Scroll on", onclick: move |_| scroll_track(&id, 1.0),
                ShowIcon { name: IconName::ChevronRight, class: "size-4" }
            }
        }
    }
}

#[component]
pub fn ShowSortTabs(
    choices: Vec<(&'static str, &'static str)>,
    chosen: Signal<&'static str>,
) -> Element {
    rsx! {
        div { role: "tablist", class: "flex w-fit flex-wrap gap-1 rounded-lg bg-muted/60 p-1",
            for (value, label) in choices {
                button {
                    r#type: "button",
                    role: "tab",
                    aria_selected: chosen() == value,
                    class: if chosen() == value { "{TAB} bg-background text-foreground shadow-sm" } else { "{TAB} text-muted-foreground hover:text-foreground" },
                    onclick: move |_| chosen.set(value),
                    "{label}"
                }
            }
        }
    }
}

fn find_badge_look(place: usize) -> &'static str {
    match place {
        1 => "bg-primary text-primary-foreground",
        2 => "bg-foreground/80 text-background",
        3 => "bg-warning text-background",
        _ => "bg-muted text-muted-foreground",
    }
}

#[component]
pub fn ShowRankBadge(place: usize) -> Element {
    rsx! {
        span { class: "absolute -left-1.5 -top-1.5 z-10 grid size-5 place-items-center rounded-full text-[0.6875rem] font-bold {find_badge_look(place)}", "{place}" }
    }
}

#[component]
pub fn ShowPanelTitle(
    icon: IconName,
    title: &'static str,
    #[props(default)] count: String,
) -> Element {
    rsx! {
        div { class: "flex items-center gap-2 text-[0.8125rem] text-muted-foreground",
            ShowIcon { name: icon, class: "size-4" }
            h2 { class: "font-medium text-foreground", "{title}" }
            if !count.is_empty() {
                span { class: "tabular-nums", "{count}" }
            }
        }
    }
}
