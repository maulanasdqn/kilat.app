use dioxus::prelude::*;

use crate::local_time::Day;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::dates::format_month_name;
use crate::views::dates::format_weekday;
use crate::views::day_count::count_days;
use crate::views::day_count::find_week_place;
use crate::views::day_count::list_month_days;
use crate::views::day_count::move_month;
use crate::views::projects::day_words::format_plan_day;

const WEEK: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const STEP: &str = "grid size-11 cursor-pointer place-items-center rounded-lg text-foreground \
    hover:bg-foreground/10 disabled:cursor-not-allowed disabled:text-foreground/35";
const DAY: &str = "h-11 cursor-pointer rounded-lg text-base disabled:cursor-not-allowed";

fn get_day_look(day: Day, chosen: Option<Day>, today: Day) -> &'static str {
    if chosen == Some(day) {
        return "bg-primary font-semibold text-primary-foreground";
    }
    if day == today {
        return "font-semibold text-foreground ring-1 ring-inset ring-foreground/40 hover:bg-foreground/10";
    }
    if count_days(day) < count_days(today) {
        return "text-foreground/35";
    }
    "text-foreground hover:bg-foreground/10"
}

fn list_open_weeks(month: Day, today: Day) -> Vec<Day> {
    let first = count_days(today) - i64::try_from(find_week_place(today)).unwrap_or_default();
    let mut days = list_month_days(month);
    days.retain(|day| count_days(*day) >= first);
    days
}

#[component]
pub fn ShowCalendar(today: Day, chosen: Signal<Option<Day>>) -> Element {
    let first = chosen
        .peek()
        .filter(|day| count_days(*day) > count_days(today));
    let mut month = use_signal(|| Day {
        date: 1,
        ..first.unwrap_or(today)
    });
    let shown = month();
    let is_first = (shown.year, shown.month) <= (today.year, today.month);
    let days = list_open_weeks(shown, today);
    let title = format!("{} {}", format_month_name(shown), shown.year);
    rsx! {
        div { class: "flex flex-col gap-1 rounded-lg bg-muted p-3", role: "group", aria_label: "{title}",
            div { class: "flex items-center",
                p { class: "flex-1 pl-1 text-base font-semibold text-foreground", aria_live: "polite", "{title}" }
                button { r#type: "button", class: STEP, disabled: is_first, aria_label: "The month before", onclick: move |_| month.set(move_month(shown, false)),
                    ShowIcon { name: IconName::ChevronRight, class: "size-5 rotate-180" }
                }
                button { r#type: "button", class: STEP, aria_label: "The next month", onclick: move |_| month.set(move_month(shown, true)),
                    ShowIcon { name: IconName::ChevronRight, class: "size-5" }
                }
            }
            div { class: "grid grid-cols-7 text-center text-[0.8125rem] leading-6 text-muted-foreground", aria_hidden: true,
                for name in WEEK {
                    span { key: "{name}", "{name}" }
                }
            }
            div { class: "grid min-h-66 auto-rows-min grid-cols-7",
                for place in 0..days.first().map_or(0, |day| find_week_place(*day)) {
                    span { key: "empty-{place}" }
                }
                for day in days {
                    ShowMonthDay { key: "{day.month}-{day.date}", day, today, chosen }
                }
            }
        }
    }
}

#[component]
fn ShowMonthDay(day: Day, today: Day, chosen: Signal<Option<Day>>) -> Element {
    let look = get_day_look(day, chosen(), today);
    let label = format!("{}, {}", format_weekday(day), format_plan_day(day, today));
    rsx! {
        button { r#type: "button", class: "{DAY} {look}", disabled: count_days(day) < count_days(today), aria_label: "{label}", aria_pressed: chosen() == Some(day), aria_current: if day == today { "date" }, onclick: move |_| chosen.set(Some(day)), "{day.date}" }
    }
}

#[cfg(test)]
#[path = "calendar_tests.rs"]
mod tests;
