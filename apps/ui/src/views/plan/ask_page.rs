use dioxus::prelude::*;

use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::plan::ask_owner::ShowAskButtons;
use crate::views::plan::ask_words::format_team_ideas;

#[component]
pub fn ShowAskPage(posts: usize) -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::WeekIdeas {}, label: "Back" }
            div { class: "flex flex-col gap-2",
                h1 { class: "text-3xl font-bold tracking-tight text-foreground", "Ask the owner for new credits" }
                p { class: "text-base leading-6 text-foreground/80", "{format_team_ideas(posts)}" }
            }
            ShowAskButtons { posts }
        }
    }
}
