use dioxus::prelude::*;

use crate::api::result_types::load_result;
use crate::api::result_types::ResultNumbers;
use crate::api::result_types::ResultRow;
use crate::api::session::use_api;
use crate::api::session::use_session;
use crate::browser::move_to_title;
use crate::browser::scroll_main_to_top;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::create::ShowPostPicture;
use crate::views::list_query::ListQuery;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::results::next_words::format_way_line;
use crate::views::results::result_form::ShowNumberForm;
use crate::views::results::result_words::find_level;
use crate::views::results::result_words::format_known;
use crate::views::results::result_words::format_place_day;
use crate::views::results::result_words::format_rate;
use crate::views::results::result_words::format_saved;
use crate::views::results::result_words::has_number;
use crate::views::results::result_words::UsualLevel;
use crate::views::results::result_words::EARLY;
use crate::views::results::saved_way::ShowNextResult;
use crate::views::results::saved_way::ShowSavedWay;

type NumberLine = (&'static str, Option<i64>, Option<i64>);

fn list_lines(row: &ResultRow, numbers: &ResultNumbers) -> Vec<NumberLine> {
    let usual = row.usual;
    let mut lines = vec![
        ("Views", Some(numbers.views), usual.views),
        ("Likes", numbers.likes, usual.likes),
        ("Comments", numbers.comments, usual.comments),
        ("Shares", numbers.shares, usual.shares),
    ];
    lines.retain(|(name, count, _)| has_number(row, (name, *count)));
    lines
}

#[component]
pub fn ShowOneResult(id: String, turn: String) -> Element {
    let pages = [(id, turn)];
    rsx! {
        for (id , turn) in pages {
            ShowResultPage { key: "{id}{turn}", id, turn }
        }
    }
}

#[component]
fn ShowResultPage(id: ReadSignal<String>, turn: ReadSignal<String>) -> Element {
    let answer = use_api(move || load_result(id(), turn()));
    let mut shown = use_signal(|| None);
    let mut is_open = use_signal(|| false);
    use_effect(move || shown.set(answer.read().clone()));
    let mut open_form = move |is_wanted| {
        is_open.set(is_wanted);
        scroll_main_to_top();
        move_to_title();
    };
    let save = move |(row, has_old): (ResultRow, bool)| {
        let way = row.way.clone().filter(|_| !has_old);
        shown.set(Some(Ok(ResultRow { way, ..row })));
        open_form(false);
    };
    let list = ListQuery::default();
    rsx! {
        div { class: "mx-auto flex w-full max-w-xl flex-col gap-6",
            ShowBackLink { to: Route::Results { list }, label: "Results" }
            match shown() {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) if error.is_missing() => rsx! {
                    h1 { class: TITLE, "kilat does not have this post" }
                },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(row)) => match row.numbers.filter(|_| !is_open()) {
                    Some(numbers) => rsx! {
                        ShowSaved { row, numbers, on_change: move |()| open_form(true) }
                    },
                    None => rsx! {
                        ShowNumberForm { has_old: row.numbers.is_some(), row, on_save: save, on_close: move |()| open_form(false) }
                    },
                },
            }
        }
    }
}

#[component]
fn ShowSaved(row: ResultRow, numbers: ResultNumbers, on_change: EventHandler<()>) -> Element {
    let mut can_look = use_signal(|| false);
    let look = move |()| {
        can_look.set(true);
        scroll_main_to_top();
        move_to_title();
    };
    let way = row.way.clone();
    let has_level = find_level(&row).is_some();
    if let Some(way) = way.clone().filter(|_| !has_level && !can_look()) {
        let line = format_way_line(&way, row.place);
        return rsx! { ShowSavedWay { way, numbers, line, on_look: look } };
    }
    rsx! {
        ShowNumbers { row: row.clone(), numbers }
        button { r#type: "button", class: SECOND, onclick: move |_| on_change.call(()), "Change the numbers" }
        if let Some(way) = way {
            ShowNextResult { next: way.next }
        }
        if find_level(&row).is_some_and(UsualLevel::is_good) {
            ShowLikeButton { id: row.post_id }
        }
    }
}

#[component]
fn ShowLikeButton(id: String) -> Element {
    let session = use_session();
    if !session.can_write() || session.is_brand_waiting() {
        return rsx! {};
    }
    rsx! {
        ShowActionBar {
            ShowMainPart {
                Link { to: Route::LikePost { id }, class: MAIN, "Make another one like this" }
            }
        }
    }
}

#[component]
fn ShowNumbers(row: ResultRow, numbers: ResultNumbers) -> Element {
    let level = find_level(&row);
    let (title, look) = match level {
        Some(level) if level.is_good() => (level.format_title(), "text-brand"),
        Some(level) => (level.format_title(), "text-foreground"),
        None => (EARLY.to_string(), "text-foreground"),
    };
    let place = row.place.get_name();
    rsx! {
        div { class: "flex items-start gap-4",
            ShowPostPicture { image: row.image_source(), class: "size-24" }
            div { class: "min-w-0",
                h1 { tabindex: "-1", class: "break-words text-[1.375rem] font-bold leading-7 text-foreground outline-none", "{row.title}" }
                p { class: "mt-1 text-[0.9375rem] leading-6 text-muted-foreground", "{format_place_day(&row)}" }
            }
        }
        div { class: "flex flex-col gap-1",
            h2 { class: "text-[1.75rem] font-bold leading-9 tracking-tight {look}", "{title}" }
            if level.is_none() {
                p { class: "text-base leading-6 text-muted-foreground", "kilat compares when 5 posts on {place} have numbers" }
            }
            if let Some(rate) = format_rate(&row) {
                p { class: "text-base leading-6 text-foreground/80", "{rate}" }
            }
        }
        dl { class: "divide-y divide-border border-y border-border",
            for (name , count , usual) in list_lines(&row, &numbers) {
                ShowNumberLine { key: "{name}", name, count, usual, has_level: level.is_some() }
            }
        }
        if let Some(saved) = format_saved(&row) {
            p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{saved}" }
        }
        if let Some(link) = row.link.clone() {
            a { href: "{link}", target: "_blank", rel: "noopener", class: SECOND, "Open the {row.get_noun()} in {place}" }
        }
    }
}

#[component]
fn ShowNumberLine(
    name: &'static str,
    count: Option<i64>,
    usual: Option<i64>,
    has_level: bool,
) -> Element {
    let line = match (count, usual) {
        (_, Some(_)) => format!("Usual {}", format_known(usual)),
        (Some(_), None) if has_level => EARLY.to_string(),
        _ => String::new(),
    };
    let look = if count.is_some() {
        "font-bold text-foreground"
    } else {
        "text-muted-foreground"
    };
    rsx! {
        div { class: "flex min-h-[4.5rem] items-center justify-between gap-4 py-3",
            dt { class: "text-[1.0625rem] leading-6 text-foreground", "{name}" }
            dd { class: "text-right",
                p { class: "text-lg leading-6 {look}", "{format_known(count)}" }
                if !line.is_empty() {
                    p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{line}" }
                }
            }
        }
    }
}
