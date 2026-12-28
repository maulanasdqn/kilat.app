use dioxus::prelude::*;

use crate::api::card_emails::save_email;
use crate::api::card_emails::save_sent;
use crate::api::card_emails::EmailWords;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectStatus;
use crate::local_time::read_day;
use crate::local_time::Day;
use crate::ui::icon::IconName;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::dates::format_weekday;
use crate::views::day_count::find_today;
use crate::views::day_count::write_day;
use crate::views::projects::calendar::ShowCalendar;
use crate::views::projects::day_words::format_plan_day;
use crate::views::projects::desk::use_desk;
use crate::views::projects::email::email_words::find_next_status;
use crate::views::projects::label_words::ShowDot;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

const ROW: &str = "flex min-h-12 items-center justify-between gap-4 text-base";

fn format_follow_day(day: Option<Day>) -> String {
    let Some(day) = day else {
        return String::new();
    };
    let today = find_today().unwrap_or(day);
    format!("{}, {}", format_weekday(day), format_plan_day(day, today))
}

#[component]
pub fn ShowSentSheet(
    card: ProjectCard,
    follow_day: String,
    words: Signal<EmailWords>,
    is_asked: Signal<bool>,
    on_close: EventHandler<()>,
) -> Element {
    let desk = use_desk();
    let attempt = use_attempt();
    let toasts = use_toasts();
    let day = use_signal(|| read_day(&follow_day));
    let project = desk.get_project();
    let status = find_next_status(&project, &card).cloned();
    let title = card.title.clone();
    let save = move |_| {
        let pair = (project.id.clone(), card.id.clone());
        let title = title.clone();
        attempt.start(async move {
            let day = day().map(write_day).unwrap_or_default();
            let pair = (pair.0.as_str(), pair.1.as_str());
            save_email(pair, &words()).await?;
            desk.save_card(save_sent(pair, &day).await?);
            toasts.show(IconName::Check, format!("You emailed {title}"));
            is_asked.set(false);
            on_close.call(());
            Ok(())
        });
    };
    rsx! {
        ShowSheet { label: "Did you send it?", place: SheetPlace::Front, on_close: move |()| is_asked.set(false),
            ShowQuestion {}
            ShowNextRows { status, day }
            ShowProblemBox { attempt }
            div { class: "flex flex-col gap-2",
                button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: save, "Yes, I sent it" }
                button { r#type: "button", class: SECOND, disabled: attempt.is_running(), onclick: move |_| is_asked.set(false), "Not yet, keep the words" }
            }
        }
    }
}

#[component]
fn ShowQuestion() -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "Did you send it?" }
            p { class: "text-base leading-6 text-foreground/85", "kilat cannot see your inbox. Your answer keeps the board correct" }
        }
    }
}

#[component]
fn ShowNextRows(status: Option<ProjectStatus>, day: Signal<Option<Day>>) -> Element {
    let mut is_open = use_signal(|| false);
    let line = format_follow_day(day());
    rsx! {
        div { class: "rounded-lg bg-muted px-4",
            if let Some(status) = status {
                div { class: "{ROW} border-b border-border",
                    span { class: "text-muted-foreground", "Status" }
                    span { class: "flex items-center gap-2 font-semibold text-foreground",
                        ShowDot { color: status.color }
                        "{status.name}"
                    }
                }
            }
            div { class: ROW,
                span { class: "text-muted-foreground", "Follow-up" }
                button { r#type: "button", class: "min-h-11 cursor-pointer text-right font-semibold text-foreground underline underline-offset-4", aria_expanded: is_open(), aria_label: "Follow-up on {line}. Change the day", onclick: move |_| is_open.toggle(), "{line}" }
            }
        }
        if let Some(today) = find_today().filter(|_| is_open()) {
            ShowCalendar { today, chosen: day }
        }
    }
}
