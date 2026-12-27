use dioxus::prelude::*;

use crate::api::plan_types::PlanDay;
use crate::api::plan_types::PostedRow;
use crate::api::post_types::Post;
use crate::api::session::use_session;
use crate::clock::format_clock;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::toast::use_toasts;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::create::WAIT_LINE;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::publish::day_choice::DayTurn;
use crate::views::publish::day_choice::ShowDaySheet;
use crate::views::publish::device_words::ShowDeviceWords;
use crate::views::publish::plan_words::find_plan_problem;
use crate::views::publish::plan_words::find_problem_page;
use crate::views::publish::plan_words::format_day_name;
use crate::views::publish::plan_words::join_places;
use crate::views::publish::round_words::format_saved_day;
use crate::views::publish::stock_words::find_stock_line;
use crate::views::publish::time_sheet::ShowTimeSheet;
use crate::views::saved_items::use_saved_items;
use crate::views::yes::format_yes_state;

const ACTION: &str = "inline-flex min-h-11 cursor-pointer items-center text-base font-semibold \
    text-foreground hover:underline";

#[component]
pub fn ShowDay(
    day: PlanDay,
    today: String,
    has_start: bool,
    on_change: EventHandler<()>,
) -> Element {
    let name = format_day_name(&day.date, (&today, &day.weekday));
    let is_empty = day.planned.is_empty() && day.posted.is_empty();
    rsx! {
        section { class: "flex flex-col gap-3",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "{name}" }
            for row in day.posted {
                ShowPostedRow { key: "{row.post.id}-{row.place.get_name()}-{row.posted_at}", row, date: day.date.clone(), on_change }
            }
            for post in day.planned {
                ShowPlannedRow { key: "{post.id}", post, on_change }
            }
            if is_empty {
                div { class: "flex flex-col items-start",
                    p { class: "text-base leading-6 text-muted-foreground", "Nothing planned" }
                    if has_start { ShowStartLink {} }
                }
            }
        }
    }
}

fn format_sender(post: &Post) -> &'static str {
    match (post.is_fully_auto(), post.has_auto_place()) {
        (true, _) => "Goes out by itself",
        (_, true) => "WordPress goes out by itself. You post the others",
        _ => "You post it from your phone",
    }
}

#[component]
fn ShowStartLink() -> Element {
    let count = use_saved_items().count_kind("ad");
    let (to, label) = match count {
        0 => (Route::Create {}, "Write a post".to_string()),
        1 => (Route::Folders {}, "Use your saved ad".to_string()),
        count => {
            let ads = format_noun_count(count, "saved ad");
            (Route::Folders {}, format!("Use one of your {ads}"))
        }
    };
    let list = ListQuery::default();
    rsx! {
        Link { to, class: ACTION, "{label}" }
        if count == 0 {
            Link { to: Route::Ads { list }, class: ACTION, "Find an ad to start from" }
        }
    }
}

#[component]
fn ShowRow(post: Post, line: String, detail: Option<String>, children: Element) -> Element {
    rsx! {
        div { class: "flex items-start gap-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-18" }
            div { class: "min-w-0 flex-1",
                p { class: "text-base font-semibold leading-6 text-foreground", "{line}" }
                p { class: "line-clamp-2 break-words text-base leading-6 text-foreground/80", "{format_post_title(&post)}" }
                if let Some(detail) = detail {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", ShowDeviceWords { text: detail } }
                }
                div { class: "flex flex-wrap gap-x-5", {children} }
            }
        }
    }
}

#[component]
fn ShowPostedRow(row: PostedRow, date: String, on_change: EventHandler<()>) -> Element {
    let mut is_open = use_signal(|| false);
    let toasts = use_toasts();
    let to = Route::PostPage {
        id: row.post.id.clone(),
    };
    let detail = if row.is_auto {
        "kilat posted it"
    } else {
        "You posted it"
    };
    let name = row.place.get_name();
    let time = row.time.as_deref().map(format_clock);
    let line = time.map_or_else(|| name.to_string(), |time| format!("{name}, {time}"));
    let turn = DayTurn {
        post_id: row.post.id.clone(),
        place: row.place,
        posted_at: row.posted_at.clone(),
        date,
        day: row.day.clone(),
    };
    let place = row.place;
    let save = move |changed: Post| {
        is_open.set(false);
        toasts.show(IconName::CircleCheck, format_saved_day(&changed, place));
        on_change.call(());
    };
    rsx! {
        ShowRow { post: row.post.clone(), line, detail,
            Link { to, class: ACTION, "Look" }
            if !row.is_auto {
                button { r#type: "button", class: ACTION, aria_label: "Change the day of {name}", onclick: move |_| is_open.set(true), "Change" }
            }
            if let Some(link) = row.link.clone() {
                a { href: "{link}", target: "_blank", rel: "noopener noreferrer", class: ACTION, "See it on your site" }
            }
        }
        if is_open() {
            ShowDaySheet { turn, on_close: move |()| is_open.set(false), on_change: save }
        }
    }
}

#[component]
fn ShowPlannedRow(post: Post, on_change: EventHandler<()>) -> Element {
    let mut is_open = use_signal(|| false);
    let session = use_session();
    let is_waiting = session.is_brand_waiting();
    let detail = if is_waiting {
        WAIT_LINE.to_string()
    } else {
        find_stock_line(&post)
            .or_else(|| format_yes_state(&post, session.can_say_yes()))
            .unwrap_or_else(|| format_sender(&post).to_string())
    };
    let id = post.id.clone();
    let places = post.plan.as_ref().map(|plan| join_places(&plan.places));
    let time = post.plan_time.as_ref().map(|time| format_clock(&time.time));
    let line = format!(
        "{}, {}",
        places.unwrap_or_default(),
        time.unwrap_or_default()
    );
    let problem = find_plan_problem(&post);
    rsx! {
        ShowRow { post: post.clone(), line, detail,
            if let Some(problem) = problem.filter(|_| !is_waiting) {
                Link { to: find_problem_page(&post), class: "{ACTION} text-warning", "{problem}" }
            } else {
                Link { to: Route::PostPage { id }, class: ACTION, "Look" }
            }
            if !is_waiting {
                button { r#type: "button", class: ACTION, onclick: move |_| is_open.set(true), "Move" }
            }
        }
        if is_open() {
            ShowTimeSheet { post: post.clone(), on_change: move |_| on_change.call(()), on_close: move |()| is_open.set(false) }
        }
    }
}
