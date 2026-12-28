use dioxus::prelude::*;

use crate::api::card_work::save_card_day;
use crate::api::card_work::WorkCard;
use crate::browser::move_lost_focus;
use crate::browser::wait_for_millis;
use crate::local_time::Day;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::day_count::build_day;
use crate::views::day_count::count_days;
use crate::views::day_count::find_today;
use crate::views::day_count::write_day;
use crate::views::projects::format_plan_day;
use crate::views::projects::get_plan_words;
use crate::views::projects::ShowCalendar;
use crate::views::projects::ShowFastDays;
use crate::views::publish::MAIN;

const NEXT_ID: &str = "next-day";
const FOCUS_MILLIS: u32 = 400;
pub const LINK: &str =
    "min-h-11 cursor-pointer rounded-md px-1 text-base font-semibold text-foreground \
    underline underline-offset-4 disabled:cursor-not-allowed disabled:opacity-60";

pub fn move_focus_later(id: &'static str) {
    dioxus::core::spawn_forever(async move {
        wait_for_millis(FOCUS_MILLIS).await;
        move_lost_focus(id);
    });
}

fn find_next_week() -> Option<Day> {
    build_day(count_days(find_today()?) + 7)
}

#[component]
pub fn ShowNextDay(card: WorkCard, on_close: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let mut is_open = use_signal(|| false);
    let title = card.title.clone();
    use_hook(|| move_focus_later(NEXT_ID));
    let owned = card.clone();
    let save = use_callback(move |day: Day| {
        let card = owned.clone();
        attempt.start(async move {
            save_card_day(&card, Some(write_day(day))).await?;
            on_close.call(());
            Ok(())
        });
    });
    let is_busy = attempt.is_running();
    rsx! {
        div { role: "status", class: "flex flex-col gap-1 rounded-lg bg-muted px-4 pb-2 pt-3",
            p { class: "text-base leading-6 text-foreground [overflow-wrap:anywhere]", "{title} is done. When is the next one?" }
            div { class: "-mx-1 flex flex-wrap gap-x-5",
                button { id: NEXT_ID, r#type: "button", class: LINK, disabled: is_busy, onclick: move |_| if let Some(day) = find_next_week() { save.call(day) }, "In a week" }
                button { r#type: "button", class: LINK, disabled: is_busy, onclick: move |_| is_open.set(true), "Pick" }
            }
            if !is_open() {
                ShowProblemBox { attempt }
            }
        }
        if is_open() {
            ShowPickSheet { card, is_busy, on_pick: move |day| save.call(day), on_close: move |()| is_open.set(false),
                ShowProblemBox { attempt }
            }
        }
    }
}

#[component]
fn ShowPickSheet(
    card: WorkCard,
    is_busy: bool,
    on_pick: EventHandler<Day>,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    let words = get_plan_words(card.template);
    let chosen = use_signal(|| None::<Day>);
    let Some(today) = find_today() else {
        return rsx! {};
    };
    rsx! {
        ShowSheet { label: words.title, place: SheetPlace::Front, on_close,
            ShowSheetHead { title: words.title, on_close }
            ShowFastDays { today, is_busy, on_pick }
            ShowCalendar { today, chosen }
            div { class: "sticky -bottom-6 z-10 -mx-5 -mb-6 flex flex-col gap-2 bg-card px-5 pb-4 empty:hidden",
                {children}
                if let Some(day) = chosen() {
                    button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| on_pick.call(day), "{words.save} {format_plan_day(day, today)}" }
                }
            }
        }
    }
}
