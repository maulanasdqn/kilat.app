use dioxus::prelude::*;

use crate::api::blog_calls::load_blog;
use crate::api::blog_calls::BlogSite;
use crate::api::plan_types::PostPlace;
use crate::api::session::use_api;
use crate::api::weekly_calls::load_weekly;
use crate::api::weekly_types::WeeklyPosts;
use crate::browser::move_to_title;
use crate::browser::scroll_main_to_top;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::plan::ShowCreateEnd;
use crate::views::publish::format_continue;
use crate::views::publish::places::find_blog_detail;
use crate::views::publish::places::set_place;
use crate::views::publish::places::ShowPlaceRow;
use crate::views::publish::places::BY_HAND;
use crate::views::publish::places::REMINDED;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::week::weekly_actions::ShowWeeklyActions;
use crate::views::week::weekly_parts::ShowCountCard;
use crate::views::week::weekly_parts::ShowPlaceCard;
use crate::views::week::weekly_parts::ShowPlanWay;
use crate::views::week::weekly_parts::ShowYesCard;
use crate::views::week::weekly_words::format_detail;
use crate::views::week::weekly_words::format_last;

const HEAD: &str = "kilat makes your posts each week";
const LINE: &str = "text-base leading-6 text-muted-foreground";
pub type Found = Signal<Option<WeeklyPosts>>;

#[component]
pub fn ShowWeekly() -> Element {
    let answer = use_api(|| async { Ok((load_weekly().await?, load_blog().await?)) });
    let found = answer.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-1 flex-col gap-6",
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok((weekly, _))) if weekly.is_plan_over() && !weekly.is_on => rsx! {
                    h1 { class: TITLE, "{HEAD}" }
                    ShowCreateEnd {}
                },
                Some(Ok((weekly, site))) => rsx! { ShowWeeklySteps { weekly, site } },
            }
        }
    }
}

fn load_again(mut saved: Found) {
    spawn(async move {
        if let Ok(weekly) = load_weekly().await {
            saved.set(Some(weekly));
            move_to_title();
        }
    });
}

fn show_step(mut is_choosing: Signal<bool>, is_first: bool) {
    is_choosing.set(is_first);
    scroll_main_to_top();
    move_to_title();
}

#[component]
fn ShowWeeklySteps(weekly: WeeklyPosts, site: BlogSite) -> Element {
    let first = weekly.places.clone();
    let mut places = use_signal(move || first);
    let is_choosing = use_signal(|| places.peek().is_empty());
    let count = use_signal(|| weekly.count);
    let saved: Found = use_signal(|| Some(weekly));
    let Some(weekly) = saved() else {
        return rsx! {};
    };
    let is_over = weekly.is_on && weekly.is_plan_over();
    rsx! {
        if is_choosing() {
            ShowPlaceStep { first: places(), site, can_remind: weekly.can_remind,
                on_choice: move |chosen| { places.set(chosen); show_step(is_choosing, false); },
            }
        } else {
            div { class: "flex flex-col gap-1",
                h1 { class: TITLE, "{HEAD}" }
                p { class: LINE, role: "status", "{format_detail(&weekly)}" }
                if let Some(line) = weekly.find_last().and_then(format_last).filter(|_| !is_over) {
                    p { class: LINE, "{line}" }
                }
            }
            if is_over {
                ShowPlanWay { count: count(), has_open_bill: weekly.next_credits.has_open_bill }
            }
            ShowCountCard { weekly: weekly.clone(), count, on_change: move |()| load_again(saved) }
            ShowPlaceCard { places: places(), on_change: move |()| show_step(is_choosing, true) }
            ShowYesCard { weekly: weekly.clone() }
            div { class: "flex-1" }
            ShowWeeklyActions { weekly, saved, count: count(), places: places() }
        }
    }
}

#[component]
fn ShowPlaceStep(
    first: Vec<PostPlace>,
    site: BlogSite,
    can_remind: bool,
    on_choice: EventHandler<Vec<PostPlace>>,
) -> Element {
    let mut chosen = use_signal(|| first);
    let detail = if can_remind { REMINDED } else { BY_HAND };
    let is_empty = chosen.read().is_empty();
    rsx! {
        div { class: "flex flex-col gap-2",
            h1 { class: TITLE, "Where do you want to post?" }
            p { class: LINE, "Choose one or more. You can change it for each post" }
        }
        div { class: "flex flex-1 flex-col gap-3",
            for place in PostPlace::list_open(site.is_open, &chosen.read()) {
                ShowPlaceRow { key: "{place.get_name()}", place, detail: find_blog_detail(place, &site).unwrap_or(detail), is_chosen: chosen.read().contains(&place), on_choice: move |place| set_place(&mut chosen.write(), place) }
            }
        }
        ShowActionBar {
            button { r#type: "button", class: MAIN, disabled: is_empty, onclick: move |_| on_choice.call(chosen()), "{format_continue(&chosen.read())}" }
        }
    }
}
