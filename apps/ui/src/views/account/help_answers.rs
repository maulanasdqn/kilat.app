use dioxus::prelude::*;

use crate::api::late_calls::load_late_posts;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::help_words::list_quick_answers;
use crate::views::account::help_words::QuickAnswer;

const LINK: &str = "mt-3 inline-flex h-12 items-center self-start rounded-lg border \
    border-foreground/40 px-4 text-base font-semibold text-foreground hover:bg-muted";

#[component]
pub fn ShowQuickAnswers(from: String) -> Element {
    let has_plan = use_session().has_plan();
    let rows = use_api(load_late_posts);
    let late = match &*rows.read() {
        Some(Ok(rows)) => rows.iter().map(|row| row.post.id.clone()).collect(),
        _ => Vec::new(),
    };
    rsx! {
        div { class: "divide-y divide-border border-y border-border",
            for item in list_quick_answers(&from, &late, has_plan) {
                ShowAnswer { key: "{item.question}", item }
            }
        }
    }
}

#[component]
fn ShowAnswer(item: QuickAnswer) -> Element {
    let (label, to) = item.link;
    rsx! {
        details { class: "group",
            summary { class: "flex min-h-14 cursor-pointer list-none items-center justify-between gap-4 text-base font-semibold text-foreground [&::-webkit-details-marker]:hidden",
                "{item.question}"
                span { class: "shrink-0 transition-transform group-open:rotate-90", ShowIcon { name: IconName::ChevronRight } }
            }
            div { class: "flex flex-col pb-5",
                ol { class: "flex list-decimal flex-col gap-1 pl-5 text-base leading-6 text-foreground/80",
                    for step in item.steps {
                        li { key: "{step}", "{step}" }
                    }
                }
                Link { to, class: LINK, "{label}" }
            }
        }
    }
}
