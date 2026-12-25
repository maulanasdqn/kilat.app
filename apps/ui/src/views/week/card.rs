use dioxus::prelude::*;

use crate::api::idea_calls::load_batch;
use crate::api::idea_calls::load_ideas;
use crate::api::idea_types::IdeaPage;
use crate::api::idea_types::PostBatch;
use crate::api::plan_types::PostWeek;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::views::publish::MAIN;
use crate::views::week::idea_words::format_card_label;
use crate::views::week::idea_words::format_card_title;
use crate::views::week::idea_words::format_sources;
use crate::views::week::writing_words::format_batch_title;

const POLL_MILLIS: u32 = 3_000;
const FULL_WEEK: usize = 3;
const SECOND: &str = "inline-flex min-h-11 w-full items-center justify-center text-base \
    font-semibold text-foreground hover:underline";
const LINE: &str = "text-base leading-6 text-foreground/80";

pub fn has_free_days(week: &PostWeek) -> bool {
    let planned: usize = week.days.iter().map(|day| day.planned.len()).sum();
    planned + week.ready.len() + week.due.len() < FULL_WEEK
}

#[component]
pub fn ShowWeekCard(week: PostWeek) -> Element {
    let mut found = use_api(|| async { Ok((load_batch().await?, load_ideas().await?)) });
    use_effect(move || {
        let is_reading = matches!(&*found.read(), Some(Ok((_, page))) if page.is_waiting());
        if is_reading {
            spawn(async move {
                wait_for_millis(POLL_MILLIS).await;
                found.restart();
            });
        }
    });
    let Some(Ok((batch, page))) = found.read().clone() else {
        return rsx! {};
    };
    if let Some(batch) = batch.filter(|batch| batch.is_running) {
        return rsx! { ShowRunningCard { batch } };
    }
    if !has_free_days(&week) {
        return rsx! {};
    }
    let has_idea = page.posts_left > 0 && !page.ideas.is_empty();
    if !has_idea && !week.ready.is_empty() {
        return rsx! {};
    }
    rsx! { ShowIdeaCard { page } }
}

#[component]
fn ShowRunningCard(batch: PostBatch) -> Element {
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5", aria_label: "Your week",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "kilat writes your posts" }
                p { class: LINE, "{format_batch_title(&batch)}" }
            }
            Link { to: Route::WeekWriting {}, class: MAIN, "See your posts" }
        }
    }
}

#[component]
fn ShowIdeaCard(page: IdeaPage) -> Element {
    let count = page.ideas.len().min(page.posts_left);
    let sources = format_sources(page.ideas.iter().take(count).map(|idea| &idea.reason));
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5", aria_label: "Ideas for your week",
            if page.is_waiting() {
                p { class: LINE, role: "status", "kilat reads your shop now to find ideas for your week" }
            }
            if count > 0 {
                div { class: "flex flex-col gap-1",
                    h2 { class: "text-xl font-bold leading-7 text-foreground", "{format_card_title(count)}" }
                    p { class: LINE, "{sources}" }
                }
                Link { to: Route::WeekIdeas {}, class: MAIN, "{format_card_label(count)}" }
                Link { to: Route::Create {}, class: SECOND, "Write one post" }
            } else {
                Link { to: Route::Create {}, class: MAIN, "Write one post" }
            }
        }
    }
}
