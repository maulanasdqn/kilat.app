use dioxus::prelude::*;

use crate::api::plan_types::PostPlace;
use crate::api::session::use_session;
use crate::api::weekly_types::WeeklyPosts;
use crate::route::Route;
use crate::views::list_query::ListQuery;
use crate::views::plan::ShowAskButtons;
use crate::views::plan::WEEKLY;
use crate::views::publish::join_places;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::week::picture_part::ShowPictureButton;
use crate::views::week::picture_words::WEEKLY_LINE;
use crate::views::week::weekly_words::format_closed_detail;
use crate::views::week::weekly_words::format_credit_day;
use crate::views::week::weekly_words::format_few_ideas;
use crate::views::week::weekly_words::format_limit;
use crate::views::week::weekly_words::format_posts;
use crate::views::week::weekly_words::format_room;

const CARD: &str = "flex items-center justify-between gap-4 rounded-lg bg-muted p-4";
const STEP: &str = "grid size-11 cursor-pointer place-items-center rounded-md border \
    border-foreground/40 text-xl font-semibold text-foreground hover:bg-foreground/10 \
    disabled:cursor-default disabled:opacity-40";
const NAME: &str = "text-lg font-bold leading-7 text-foreground";
const LINE: &str = "text-[0.9375rem] leading-[1.375rem] text-foreground/80";

#[component]
pub fn ShowCountCard(
    weekly: WeeklyPosts,
    count: Signal<usize>,
    on_change: EventHandler<()>,
) -> Element {
    let shown = count();
    let is_open = !weekly.is_plan_over();
    rsx! {
        section { class: "flex flex-col gap-2", aria_label: "How many posts",
            div { class: CARD,
                div { class: "min-w-0", aria_live: "polite",
                    h2 { class: NAME, "{format_posts(shown)}" }
                    p { class: LINE, "{format_limit(shown, weekly.post_credits)}" }
                }
                div { class: "flex shrink-0 gap-2",
                    button { r#type: "button", class: STEP, aria_label: "One post less", disabled: shown <= 1, onclick: move |_| count -= 1, "−" }
                    button { r#type: "button", class: STEP, aria_label: "One post more", disabled: shown >= weekly.most, onclick: move |_| count += 1, "+" }
                }
            }
            if let Some(line) = format_room(shown, weekly.posts_left).filter(|_| is_open) {
                p { class: LINE, role: "status", "{line}" }
                if let Some(line) = format_credit_day(&weekly) {
                    p { class: LINE, "{line}" }
                }
                if weekly.post_credits.is_some() && weekly.next_credits.can_add {
                    ShowCreditWay { count: shown, has_open_bill: weekly.next_credits.has_open_bill }
                }
            }
            if is_open {
                ShowIdeaWay { weekly: weekly.clone(), count: shown, on_change }
            }
        }
    }
}

#[component]
fn ShowIdeaWay(weekly: WeeklyPosts, count: usize, on_change: EventHandler<()>) -> Element {
    if weekly.can_use_picture() {
        return rsx! {
            p { class: LINE, "{WEEKLY_LINE}" }
            ShowPictureButton { on_done: on_change }
        };
    }
    let (page, label) = if weekly.idea_next.can_follow {
        let list = ListQuery::default();
        (Route::Brands { list }, "Follow a brand")
    } else {
        (Route::WeekIdeas {}, "Add my own idea")
    };
    let line = format_few_ideas(count.min(weekly.posts_left), &weekly);
    rsx! {
        if let Some(line) = line {
            p { class: LINE, role: "status", "{line}" }
            Link { to: page, class: SECOND, "{label}" }
        }
    }
}

fn build_credit_page(count: usize) -> Route {
    Route::EmptyCredits {
        posts: count,
        post: WEEKLY.to_string(),
    }
}

#[component]
fn ShowCreditWay(count: usize, has_open_bill: bool) -> Element {
    let is_owner = use_session().can_choose_plan();
    if is_owner && has_open_bill {
        return rsx! {
            Link { to: Route::LateBillPage {}, class: SECOND, "See the bill" }
        };
    }
    let label = if is_owner {
        "Get more credits"
    } else {
        "Ask the owner for more credits"
    };
    rsx! {
        Link { to: build_credit_page(count), class: SECOND, "{label}" }
    }
}

#[component]
pub fn ShowPlanWay(count: usize, has_open_bill: bool) -> Element {
    if !use_session().can_choose_plan() {
        return rsx! { ShowAskButtons {} };
    }
    if has_open_bill {
        return rsx! {
            Link { to: Route::LateBillPage {}, class: MAIN, "See the bill" }
        };
    }
    rsx! {
        Link { to: build_credit_page(count), class: MAIN, "Choose a plan" }
    }
}

#[component]
pub fn ShowPlaceCard(places: Vec<PostPlace>, on_change: EventHandler<()>) -> Element {
    rsx! {
        section { class: CARD, aria_label: "Where you post",
            div { class: "min-w-0",
                h2 { class: NAME, "Where you post" }
                p { class: LINE, "{join_places(&places)}" }
            }
            button { r#type: "button", class: "inline-flex min-h-11 shrink-0 cursor-pointer items-center text-base font-semibold text-foreground hover:underline", aria_label: "Change where you post", onclick: move |_| on_change.call(()), "Change" }
        }
    }
}

#[component]
pub fn ShowYesCard(weekly: WeeklyPosts) -> Element {
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { id: "yes-title", class: "text-xl font-bold leading-7 text-foreground", "Before a post goes out" }
            div { role: "radiogroup", aria_labelledby: "yes-title", class: "flex flex-col gap-3",
                label { class: "relative flex items-center justify-between gap-4 rounded-lg border-2 border-foreground bg-muted p-4 focus-within:ring-2 focus-within:ring-ring",
                    input { class: "sr-only", r#type: "radio", name: "yes", checked: true }
                    span { class: "min-w-0",
                        span { class: "block {NAME}", "Ask me first" }
                        span { class: "block {LINE}", "Nothing goes out before you say yes" }
                    }
                    span { class: "grid size-6 shrink-0 place-items-center rounded-full bg-foreground", aria_hidden: true,
                        span { class: "size-2.5 rounded-full bg-background" }
                    }
                }
                label { class: "relative block rounded-lg border-2 border-transparent bg-muted p-4",
                    input { class: "sr-only", r#type: "radio", name: "yes", disabled: true }
                    span { class: "block text-lg font-bold leading-7 text-foreground/70", "Post it without me" }
                    span { class: "block text-[0.9375rem] leading-[1.375rem] text-foreground/70", "{format_closed_detail(&weekly)}" }
                }
            }
        }
    }
}
