use dioxus::prelude::*;

use crate::api::plan_calls::save_posted_day;
use crate::api::plan_types::PostPlace;
use crate::api::plan_types::PostedDay;
use crate::api::post_types::Post;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::publish::post_loader::SECOND;

const DAY: &str =
    "flex min-h-12 flex-1 cursor-pointer items-center justify-center whitespace-nowrap \
    rounded-lg border px-2 text-base font-semibold disabled:cursor-not-allowed disabled:opacity-60";
const CHOSEN: &str = "border-primary bg-primary text-primary-foreground";
const OPEN: &str = "border-foreground/40 text-foreground hover:bg-muted";

#[derive(Clone, Debug, PartialEq)]
pub struct DayTurn {
    pub post_id: String,
    pub place: PostPlace,
    pub posted_at: String,
    pub date: String,
    pub day: String,
}

#[component]
pub fn ShowDayChoice(turn: DayTurn, on_change: EventHandler<Post>) -> Element {
    let attempt = use_attempt();
    let is_other = !matches!(turn.day.as_str(), "today" | "yesterday");
    let mut is_open = use_signal(|| is_other);
    let row = turn.clone();
    let save = use_callback(move |day: PostedDay| {
        let row = row.clone();
        attempt.start(async move {
            let place = (row.place, row.posted_at.as_str());
            on_change.call(save_posted_day(&row.post_id, place, &day).await?);
            Ok(())
        });
    });
    let is_busy = attempt.is_running();
    rsx! {
        div { class: "flex flex-col gap-3",
            div { class: "flex flex-wrap gap-2",
                ShowDayButton { label: "Today", is_chosen: turn.day == "today" && !is_open(), is_busy, on_pick: move |()| save.call(PostedDay::Today) }
                ShowDayButton { label: "Yesterday", is_chosen: turn.day == "yesterday" && !is_open(), is_busy, on_pick: move |()| save.call(PostedDay::Yesterday) }
                ShowDayButton { label: "Other day", is_chosen: is_open(), is_busy, on_pick: move |()| is_open.set(true) }
            }
            if is_open() {
                ShowDayForm { date: turn.date.clone(), is_busy, on_save: move |date| save.call(PostedDay::On { date }) }
            }
            ShowProblemBox { attempt }
            button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| save.call(PostedDay::NotYet), "I did not post it yet" }
        }
    }
}

#[component]
fn ShowDayButton(
    label: &'static str,
    is_chosen: bool,
    is_busy: bool,
    on_pick: EventHandler<()>,
) -> Element {
    let look = if is_chosen { CHOSEN } else { OPEN };
    rsx! {
        button { r#type: "button", class: "{DAY} {look}", aria_pressed: "{is_chosen}", disabled: is_busy, onclick: move |_| on_pick.call(()), "{label}" }
    }
}

#[component]
fn ShowDayForm(date: String, is_busy: bool, on_save: EventHandler<String>) -> Element {
    let mut chosen = use_signal(|| date);
    let save = move |event: FormEvent| {
        event.prevent_default();
        on_save.call(chosen());
    };
    rsx! {
        form { class: "flex flex-col gap-3", onsubmit: save,
            label { class: "flex flex-col gap-2 text-base font-semibold text-foreground", "Day"
                input { class: FIELD, r#type: "date", required: true, value: "{chosen}", oninput: move |event| chosen.set(event.value()) }
            }
            ShowSubmitButton { label: "Save the day", is_running: is_busy }
        }
    }
}

#[component]
pub fn ShowDaySheet(
    turn: DayTurn,
    on_change: EventHandler<Post>,
    on_close: EventHandler<()>,
) -> Element {
    let title = format!("When did you post it on {}?", turn.place.get_name());
    rsx! {
        ShowSheet { label: title.clone(), on_close,
            ShowSheetHead { title, on_close }
            ShowDayChoice { turn, on_change }
        }
    }
}
