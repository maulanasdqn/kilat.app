use dioxus::prelude::*;
use serde_json::json;

use crate::api::project_types::ProjectCard;
use crate::local_time::read_day;
use crate::local_time::Day;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::dates::format_weekday;
use crate::views::day_count::build_day;
use crate::views::day_count::count_days;
use crate::views::day_count::find_today;
use crate::views::day_count::write_day;
use crate::views::projects::calendar::ShowCalendar;
use crate::views::projects::card_sheets::save_fields;
use crate::views::projects::day_words::find_day_words;
use crate::views::projects::day_words::format_plan_day;
use crate::views::projects::day_words::get_plan_words;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::publish::MAIN;

const FAST_DAYS: [(&str, i64); 3] = [("Tomorrow", 1), ("In 3 days", 3), ("In a week", 7)];
const FAST: &str = "flex min-h-13 w-full cursor-pointer items-center gap-3 border-b border-border \
    py-3 text-left text-base last:border-b-0 hover:bg-muted/60 disabled:cursor-not-allowed \
    disabled:opacity-60";
const REMOVE: &str = "min-h-11 w-full cursor-pointer rounded-lg text-base font-semibold \
    text-foreground/85 hover:bg-muted disabled:cursor-not-allowed disabled:opacity-60";

fn format_fast_day(day: Day, today: Day) -> String {
    let weekday = format_weekday(day);
    if count_days(day) == count_days(today) + 1 {
        return weekday.to_string();
    }
    format!("{weekday}, {}", format_plan_day(day, today))
}

#[component]
pub fn ShowOpenDay(id: String) -> Element {
    let desk = use_desk();
    let card = desk.board.read().find_card(&id).cloned();
    match card {
        Some(card) => rsx! { ShowDaySheet { card, on_close: move |()| desk.close() } },
        None => rsx! {},
    }
}

#[component]
pub fn ShowDaySheet(card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let desk = use_desk();
    let attempt = use_attempt();
    let words = get_plan_words(desk.get_project().template);
    let old = card.day.as_ref().and_then(|day| read_day(day));
    let chosen = use_signal(|| old);
    let id = card.id.clone();
    let save = use_callback(move |day: Option<Day>| {
        let body = json!({ "day": day.map(write_day) });
        save_fields((desk, attempt), (id.clone(), body), on_close);
    });
    let Some(today) = find_today() else {
        return rsx! {};
    };
    let is_busy = attempt.is_running();
    rsx! {
        ShowSheet { label: words.title, place: SheetPlace::Front, on_close,
            ShowSheetHead { title: words.title, on_close }
            ShowFastDays { today, is_busy, on_pick: move |day| save.call(Some(day)) }
            ShowCalendar { today, chosen }
            div { class: "sticky -bottom-6 z-10 -mx-5 -mb-6 flex flex-col gap-2 bg-card px-5 pb-4 empty:hidden",
                ShowProblemBox { attempt }
                if let Some(day) = chosen() {
                    button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| save.call(Some(day)), "{words.save} {format_plan_day(day, today)}" }
                }
                if old.is_some() {
                    button { r#type: "button", class: REMOVE, disabled: is_busy, onclick: move |_| save.call(None), "Remove the day" }
                }
            }
        }
    }
}

#[component]
fn ShowFastDays(today: Day, is_busy: bool, on_pick: EventHandler<Day>) -> Element {
    let days = FAST_DAYS.into_iter().filter_map(|(name, count)| {
        let day = build_day(count_days(today) + count)?;
        Some((name, day))
    });
    rsx! {
        div { class: "flex flex-col",
            for (name, day) in days {
                button { key: "{name}", r#type: "button", class: FAST, disabled: is_busy, onclick: move |_| on_pick.call(day),
                    span { class: "flex-1 font-semibold text-foreground", "{name}" }
                    span { class: "text-[0.9375rem] text-muted-foreground", "{format_fast_day(day, today)}" }
                }
            }
        }
    }
}

#[component]
pub fn ShowCardDay(
    card: ProjectCard,
    #[props(default = "min-h-6")] class: &'static str,
) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let Some(words) = find_day_words(&project, &card) else {
        return rsx! {};
    };
    let name = get_plan_words(project.template).name;
    let label = format!("{name} of {}: {}", card.title, words.format_full());
    rsx! {
        button { r#type: "button", class: "relative z-10 shrink-0 cursor-pointer whitespace-nowrap rounded text-left hover:underline {class} {words.turn.get_look()}", aria_label: label, aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Day(card.id.clone())), "{words.text}" }
    }
}
