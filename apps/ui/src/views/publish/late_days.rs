use dioxus::prelude::*;

use crate::api::late_calls::load_late_posts;
use crate::api::late_calls::load_time_name;
use crate::api::late_calls::save_late_days;
use crate::api::late_calls::LatePost;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::late_list::ShowNoLate;
use crate::views::publish::late_words::format_new_time;
use crate::views::publish::late_words::format_new_title;
use crate::views::publish::late_words::format_old_plan;
use crate::views::publish::late_words::format_saved_days;
use crate::views::publish::late_words::format_use_days;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::MAIN;
use crate::views::publish::time_sheet::ShowTimeForm;

const CHANGE: &str = "min-h-11 shrink-0 cursor-pointer text-base font-semibold text-foreground \
    hover:underline";

#[component]
pub fn ShowLateDays() -> Element {
    let late = use_api(load_late_posts);
    let answer = late.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-4",
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            match answer {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(rows)) if rows.is_empty() => rsx! { ShowNoLate {} },
                Some(Ok(rows)) => rsx! { ShowNewDays { rows } },
            }
        }
    }
}

#[component]
fn ShowNewDays(rows: Vec<LatePost>) -> Element {
    let mut rows = use_signal(|| rows);
    let count = rows.read().len();
    let mut open_row = use_signal(|| None);
    let (pages, toasts, attempt) = (navigator(), use_toasts(), use_attempt());
    let (title, detail) = format_new_title(count);
    let on_save = move |row: LatePost| {
        if let Some(mut old) = open_row().and_then(|place| rows.get_mut(place)) {
            *old = row;
        }
    };
    let save = move |_| {
        attempt.start(async move {
            save_late_days(rows()).await?;
            toasts.show(IconName::CircleCheck, format_saved_days(count));
            pages.replace(Route::Publish {});
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowPostTitle { title }
            p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
        }
        div { class: "flex flex-col",
            for (place, row) in rows().into_iter().enumerate() {
                ShowNewDay { key: "{row.post.id}", row, on_open: move |()| open_row.set(Some(place)) }
            }
        }
        ShowProblemBox { attempt }
        ShowActionBar {
            ShowMainPart {
                button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: save, "{format_use_days(count)}" }
            }
        }
        if let Some(row) = open_row().and_then(|place| rows.get(place).map(|row| row.clone())) {
            ShowDaySheet { row, on_save, on_close: move |()| open_row.set(None) }
        }
    }
}

#[component]
fn ShowNewDay(row: LatePost, on_open: EventHandler<()>) -> Element {
    let label = format!("Change the day of {}", format_post_title(&row.post));
    rsx! {
        div { class: "flex items-center gap-3 border-t border-border py-2",
            ShowPostPicture { image: row.post.product.image_source(), class: "size-14" }
            div { class: "min-w-0 flex-1",
                p { class: "text-base font-semibold leading-6 text-foreground", "{format_new_time(&row.time)}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{format_old_plan(&row)}" }
            }
            button { r#type: "button", class: CHANGE, aria_label: "{label}", onclick: move |_| on_open.call(()), "Change" }
        }
    }
}

#[component]
fn ShowDaySheet(
    row: LatePost,
    on_save: EventHandler<LatePost>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let old = row.clone();
    let save = move |(date, time): (String, String)| {
        let old = old.clone();
        attempt.start(async move {
            let time = load_time_name(&date, &time).await?;
            on_save.call(LatePost { time, ..old });
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: "Change the time", on_close,
            ShowSheetHead { title: "Change the time", on_close }
            ShowTimeForm { time: row.time, is_running: attempt.is_running(), on_save: save }
            ShowProblemBox { attempt }
        }
    }
}
