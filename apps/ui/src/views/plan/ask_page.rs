use dioxus::prelude::*;

use crate::layout::ShowBackLink;
use crate::views::plan::ask_owner::ShowAskButtons;
use crate::views::plan::stopped_work::StoppedWork;

#[component]
pub fn ShowAskPage(work: StoppedWork) -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: work.find_page(), label: "Back" }
            div { class: "flex flex-col gap-2",
                h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Ask the owner for new credits" }
                p { class: "text-base leading-6 text-foreground/80", "{work.format_team_line()}" }
            }
            ShowAskButtons { posts: work.count_posts() }
        }
    }
}
