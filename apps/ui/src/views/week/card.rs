use dioxus::prelude::*;

use crate::api::client::ApiError;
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
use crate::views::week::idea_words::list_sources;
use crate::views::week::picture_part::ShowPicturePart;
use crate::views::week::wait_card::ShowWaitPart;
use crate::views::week::writing_words::format_batch_title;

const READ_MILLIS: u32 = 3_000;
const WRITE_MILLIS: u32 = 8_000;
pub const READ_LINE: &str = "kilat reads your shop now to find ideas for your week";
const FULL_WEEK: usize = 3;
pub const SECOND: &str = "inline-flex min-h-11 w-full items-center justify-center text-base \
    font-semibold text-foreground hover:underline";
pub const LINE: &str = "text-base leading-6 text-foreground/80";

pub fn has_free_days(week: &PostWeek) -> bool {
    let planned: usize = week.days.iter().map(|day| day.planned.len()).sum();
    planned + week.ready.len() + week.due.len() < FULL_WEEK
}

pub type FoundIdeas = Result<(Option<PostBatch>, IdeaPage), ApiError>;

fn find_pause(found: &FoundIdeas) -> Option<u32> {
    let (batch, page) = found.as_ref().ok()?;
    if batch.as_ref().is_some_and(|batch| batch.is_running) {
        return Some(WRITE_MILLIS);
    }
    page.is_waiting().then_some(READ_MILLIS)
}

pub fn use_week_ideas() -> Resource<FoundIdeas> {
    let mut found = use_api(|| async { Ok((load_batch().await?, load_ideas().await?)) });
    use_effect(move || {
        let pause = found.read().as_ref().and_then(find_pause);
        if let Some(pause) = pause {
            spawn(async move {
                wait_for_millis(pause).await;
                found.restart();
            });
        }
    });
    found
}

pub fn use_batch_end(found: Resource<FoundIdeas>, on_end: Callback<()>) {
    let mut was_running = use_signal(|| false);
    use_effect(move || {
        let Some(Ok((batch, _))) = &*found.read() else {
            return;
        };
        let is_running = batch.as_ref().is_some_and(|batch| batch.is_running);
        if *was_running.peek() && !is_running {
            on_end.call(());
        }
        was_running.set(is_running);
    });
}

#[component]
pub fn ShowWeekCard(week: PostWeek, on_change: EventHandler<()>) -> Element {
    let found = use_week_ideas();
    use_batch_end(found, use_callback(move |()| on_change.call(())));
    let Some(Ok((batch, page))) = found.read().clone() else {
        return rsx! {};
    };
    if let Some(batch) = batch.filter(|batch| batch.is_running) {
        return rsx! { ShowRunningCard { batch } };
    }
    if !has_free_days(&week) {
        return rsx! {};
    }
    if page.is_stopped() {
        let count = page.ideas.len();
        return rsx! {
            section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5", aria_label: "Ideas for your week",
                ShowWaitPart { page, count, has_link: true }
            }
        };
    }
    let has_idea = page.posts_left > 0 && !page.ideas.is_empty();
    if !has_idea && !week.ready.is_empty() {
        return rsx! {};
    }
    rsx! { ShowIdeaCard { page } }
}

#[component]
pub fn ShowRunningCard(batch: PostBatch) -> Element {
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
    if page.can_use_picture() {
        return rsx! {
            section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5", aria_label: "Ideas for your week",
                ShowPicturePart { count: page.ideas.len() }
            }
        };
    }
    let sources = list_sources(page.ideas.iter().take(count).map(|idea| &idea.reason));
    rsx! {
        section { class: "flex flex-col gap-4 rounded-lg bg-muted p-5", aria_label: "Ideas for your week",
            if page.is_waiting() {
                p { class: LINE, role: "status", "{READ_LINE}" }
            }
            if count > 0 {
                div { class: "flex flex-col gap-1",
                    h2 { class: "text-xl font-bold leading-7 text-foreground", "{format_card_title(count)}" }
                    p { class: LINE, "They come from {sources}" }
                }
                Link { to: Route::WeekIdeas {}, class: MAIN, "{format_card_label(count)}" }
                Link { to: Route::Create {}, class: SECOND, "Write one post" }
            } else {
                Link { to: Route::Create {}, class: MAIN, "Write one post" }
            }
        }
    }
}
