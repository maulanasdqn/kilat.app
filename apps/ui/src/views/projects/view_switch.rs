use dioxus::prelude::*;

use crate::api::project_types::ProjectView;
use crate::views::projects::desk::use_desk;

const VIEWS: [(ProjectView, &str, &str); 2] = [
    (ProjectView::Board, "Board", "board"),
    (ProjectView::List, "List", "list"),
];

pub fn find_view(wanted: &str) -> Option<ProjectView> {
    let mut views = VIEWS.into_iter();
    let found = views.find(|(_, _, key)| *key == wanted);
    found.map(|(view, _, _)| view)
}

pub fn get_view_key(view: ProjectView) -> &'static str {
    match view {
        ProjectView::Board => "board",
        ProjectView::List => "list",
    }
}

#[component]
pub fn ShowViewSwitch() -> Element {
    let desk = use_desk();
    let now = desk.get_view();
    rsx! {
        div { class: "flex h-11 shrink-0 items-center gap-1 rounded-lg border border-border px-1", role: "group", aria_label: "Show it as",
            for (view, name, key) in VIEWS {
                ShowViewButton { key: "{key}", name, is_on: view == now, on_tap: move |()| desk.set_view(view) }
            }
        }
    }
}

#[component]
fn ShowViewButton(name: &'static str, is_on: bool, on_tap: EventHandler<()>) -> Element {
    let look = if is_on {
        "bg-foreground/20 font-semibold text-foreground"
    } else {
        "font-medium text-foreground/85 hover:bg-muted"
    };
    rsx! {
        button { r#type: "button", class: "relative h-9 cursor-pointer rounded-md px-3 text-[0.9375rem] after:absolute after:-inset-y-1 after:inset-x-0 {look}", aria_pressed: is_on, onclick: move |_| on_tap.call(()), "{name}" }
    }
}
