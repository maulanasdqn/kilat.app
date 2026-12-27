use dioxus::prelude::*;

use crate::api::idea_types::IdeaPage;
use crate::api::plan_calls::load_plan_week;
use crate::api::plan_types::PostWeek;
use crate::api::post_types::Post;
use crate::api::session::use_api;
use crate::browser::wait_for_return;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::create::ShowPostPicture;
use crate::views::publish::MAIN;
use crate::views::week::card::has_free_days;
use crate::views::week::card::use_batch_end;
use crate::views::week::card::use_week_ideas;
use crate::views::week::card::ShowRunningCard;
use crate::views::week::card::LINE;
use crate::views::week::card::READ_LINE;
use crate::views::week::home_words::count_planned;
use crate::views::week::home_words::find_next_post;
use crate::views::week::home_words::format_empty_title;
use crate::views::week::home_words::format_more_ideas;
use crate::views::week::home_words::format_next_detail;
use crate::views::week::home_words::format_next_title;
use crate::views::week::idea_words::format_card_label;
use crate::views::week::idea_words::format_ideas;
use crate::views::week::idea_words::list_sources;
use crate::views::week::picture_part::ShowPicturePart;
use crate::views::week::wait_card::ShowWaitPart;

const CARD: &str = "mt-4 flex flex-col gap-4 rounded-lg bg-muted p-4";
const HEAD: &str = "text-xl font-bold leading-7 text-foreground";

#[component]
pub fn ShowHomeWeek(waiting: Vec<String>, on_change: EventHandler<()>) -> Element {
    let mut week = use_api(|| load_plan_week(0));
    let mut found = use_week_ideas();
    let on_end = use_callback(move |()| {
        week.restart();
        on_change.call(());
    });
    use_batch_end(found, on_end);
    use_future(move || async move {
        loop {
            wait_for_return().await;
            week.restart();
            found.restart();
        }
    });
    let (Some(Ok(week)), Some(Ok((batch, page)))) = (week(), found()) else {
        return rsx! {};
    };
    if let Some(batch) = batch.filter(|batch| batch.is_running) {
        return rsx! {
            div { class: "mt-4", ShowRunningCard { batch } }
        };
    }
    if count_planned(&week) > 0 {
        return rsx! { ShowPlannedCard { week, page, waiting } };
    }
    let has_open_post = !week.ready.is_empty() || !week.due.is_empty();
    if page.is_stopped() && has_free_days(&week) {
        return rsx! { ShowStoppedCard { page } };
    }
    let is_hidden = page.posts_left == 0 || !has_free_days(&week);
    if is_hidden || (has_open_post && page.ideas.is_empty()) {
        return rsx! {};
    }
    rsx! { ShowEmptyCard { week, page } }
}

#[component]
fn ShowStoppedCard(page: IdeaPage) -> Element {
    rsx! {
        section { class: CARD, aria_label: "Your week",
            ShowWaitPart { count: page.ideas.len(), page, has_link: true, has_bill_card: true }
        }
    }
}

#[component]
fn ShowPlannedCard(week: PostWeek, page: IdeaPage, waiting: Vec<String>) -> Element {
    let count = if has_free_days(&week) {
        page.ideas.len().min(page.posts_left)
    } else {
        0
    };
    let next = find_next_post(&week, &waiting);
    let is_stopped = page.is_stopped() && has_free_days(&week);
    if next.is_none() && count == 0 && !is_stopped {
        return rsx! {};
    }
    let gap = if next.is_some() {
        "border-t border-border pt-4"
    } else {
        ""
    };
    rsx! {
        section { class: CARD, aria_label: "Your week",
            if let Some(post) = next {
                ShowNextPost { post }
            }
            if page.can_use_picture() && count > 0 {
                div { class: "flex flex-col gap-4 {gap}",
                    ShowPicturePart { count: page.ideas.len() }
                }
            } else if count > 0 {
                div { class: "flex flex-col gap-3 {gap}",
                    p { class: LINE, "{format_more_ideas(&week, count)}" }
                    Link { to: Route::WeekIdeas {}, class: MAIN, "{format_card_label(count)}" }
                }
            }
            if is_stopped {
                div { class: "flex flex-col gap-4 {gap}",
                    ShowWaitPart { count: page.ideas.len(), page, has_link: true, has_bill_card: true }
                }
            }
        }
    }
}

#[component]
fn ShowNextPost(post: Post) -> Element {
    let title = post
        .plan_time
        .as_ref()
        .map(format_next_title)
        .unwrap_or_default();
    let detail = format_next_detail(&post).unwrap_or_default();
    rsx! {
        Link { to: Route::PostPage { id: post.id.clone() }, class: "group flex items-center gap-4 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
            ShowPostPicture { image: post.product.image_source(), class: "size-18" }
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                h2 { class: "break-words text-lg font-bold leading-[1.625rem] text-foreground group-hover:underline", "{title}" }
                p { class: "break-words text-[0.9375rem] leading-6 text-foreground/80", "{detail}" }
            }
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0" }
        }
    }
}

#[component]
fn ShowEmptyCard(week: PostWeek, page: IdeaPage) -> Element {
    let count = page.ideas.len().min(page.posts_left);
    if page.can_use_picture() {
        return rsx! {
            section { class: CARD, aria_label: "Your week",
                ShowPicturePart { count: page.ideas.len() }
            }
        };
    }
    let sources = list_sources(page.ideas.iter().take(count).map(|idea| &idea.reason));
    rsx! {
        section { class: CARD, aria_label: "Your week",
            div { class: "flex flex-col gap-1",
                h2 { class: HEAD, "{format_empty_title(&week)}" }
                if count > 0 {
                    p { class: LINE, "kilat has {format_ideas(count)} from {sources}" }
                } else if page.is_waiting() {
                    p { class: LINE, role: "status", "{READ_LINE}" }
                }
            }
            if count > 0 {
                Link { to: Route::WeekIdeas {}, class: MAIN, "{format_card_label(count)}" }
            } else {
                Link { to: Route::Create {}, class: MAIN, "Write one post" }
            }
        }
    }
}
