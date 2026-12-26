use dioxus::prelude::*;

use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::yes::words::format_asked_end;

#[component]
pub fn ShowAskedEnd(
    given: usize,
    asked: usize,
    line: Option<String>,
    children: Element,
) -> Element {
    rsx! {
        ShowBackLink { to: Route::Publish {}, label: "Publish" }
        div { class: "flex flex-col gap-1",
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "{format_asked_end(given, asked)}" }
            if let Some(line) = line {
                p { class: "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{line}" }
            }
        }
        {children}
        div { class: "flex-1" }
        ShowActionBar {
            ShowMainPart { Link { to: Route::Publish {}, class: MAIN, "See my week" } }
        }
    }
}
