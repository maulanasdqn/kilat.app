use dioxus::prelude::*;

use crate::api::card_emails::load_email;
use crate::api::card_emails::write_email;
use crate::api::card_emails::EmailDesk;
use crate::api::card_emails::EmailState;
use crate::api::client::ApiError;
use crate::api::project_types::ProjectCard;
use crate::api::session::use_api;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::projects::card_head::BACK;
use crate::views::projects::card_head::LINK;
use crate::views::projects::desk::use_desk;
use crate::views::projects::email::contact::EMAIL_TURNS;
use crate::views::projects::email::email_words::format_new_line;
use crate::views::projects::email::email_words::format_turn;
use crate::views::projects::email::email_words::is_writing;
use crate::views::projects::email::postal_form::ShowPostalForm;
use crate::views::projects::email::ready::ShowReadyEmail;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::waiting::move_focus_later;

const POLL_MILLIS: u32 = 1500;
pub const BODY: &str = "flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 pb-6 pt-4";
const TITLE: &str = "text-3xl font-bold leading-10 tracking-tight text-foreground";
const NOTE: &str = "text-base leading-6 text-muted-foreground";

pub type DeskAnswer = Resource<Result<EmailDesk, ApiError>>;

#[derive(Clone, Copy, PartialEq)]
pub struct EmailWork {
    pub answer: DeskAnswer,
    pub attempt: Attempt,
    pub on_write: Callback<bool>,
    pub is_postal: Signal<bool>,
}

fn use_email_work(pair: (String, String)) -> EmailWork {
    let read = pair.clone();
    let mut answer = use_api(move || {
        let pair = read.clone();
        async move { load_email((&pair.0, &pair.1)).await }
    });
    let poll = pair.clone();
    use_future(move || {
        let pair = poll.clone();
        async move {
            loop {
                wait_for_millis(POLL_MILLIS).await;
                let is_late = matches!(&*answer.peek(), Some(Ok(desk)) if is_writing(desk));
                if !is_late {
                    continue;
                }
                if let Ok(desk) = load_email((&pair.0, &pair.1)).await {
                    answer.set(Some(Ok(desk)));
                }
            }
        }
    });
    let attempt = use_attempt();
    let on_write = use_callback(move |is_in_us: bool| {
        let pair = pair.clone();
        attempt.start(async move {
            let desk = write_email((&pair.0, &pair.1), is_in_us).await?;
            answer.set(Some(Ok(desk)));
            Ok(())
        });
    });
    EmailWork {
        answer,
        attempt,
        on_write,
        is_postal: use_signal(|| false),
    }
}

#[component]
pub fn ShowEmailPage(card: ProjectCard, on_close: EventHandler<()>) -> Element {
    let board = use_desk();
    let pair = (board.board.peek().project.id.clone(), card.id.clone());
    let work = use_email_work(pair);
    let close = move |()| {
        *EMAIL_TURNS.write() += 1;
        on_close.call(());
        move_focus_later(BACK);
    };
    let found = work.answer.read().clone();
    rsx! {
        ShowSheet { label: "The email to {card.title}", place: SheetPlace::Page, on_close: close,
            div { class: "flex shrink-0 px-5 pt-3",
                button { r#type: "button", class: "{LINK} min-w-0 gap-2 text-base", onclick: move |_| close(()),
                    ShowIcon { name: IconName::ArrowLeft }
                    span { class: "truncate", "{card.title}" }
                }
            }
            match found {
                None => rsx! { div { class: BODY, ShowLoadingRows {} } },
                Some(Err(error)) => rsx! { div { class: BODY, ShowErrorCard { error } } },
                Some(Ok(desk)) => rsx! { ShowEmailTurn { card, desk, work, on_close: close } },
            }
        }
    }
}

#[component]
fn ShowEmailTurn(
    card: ProjectCard,
    desk: EmailDesk,
    work: EmailWork,
    on_close: EventHandler<()>,
) -> Element {
    let mut is_postal = work.is_postal;
    let mut answer = work.answer;
    let has_postal = desk.postal_address.is_some();
    if !has_postal || is_postal() {
        let on_saved = move |()| {
            is_postal.set(false);
            if has_postal {
                answer.restart();
            } else {
                work.on_write.call(false);
            }
        };
        return rsx! {
            div { class: BODY,
                ShowPostalForm { old: desk.postal_address, on_saved }
                ShowProblemBox { attempt: work.attempt }
            }
        };
    }
    let state = desk.find_open_email().map(|email| email.state);
    match state {
        Some(EmailState::Ready) => rsx! { ShowReadyEmail { card, desk, work, on_close } },
        Some(EmailState::Writing) => rsx! { ShowWriting { website: desk.website } },
        Some(EmailState::Asking) => rsx! { ShowCountry { title: card.title, work, on_close } },
        Some(EmailState::Failed) | None => rsx! { ShowFailed { desk, work } },
    }
}

#[component]
fn ShowWriting(website: Option<String>) -> Element {
    let line = match website {
        Some(website) => format!("kilat reads {website} and finds a reason to write"),
        None => "kilat uses the facts about your brand".to_string(),
    };
    rsx! {
        div { class: BODY, role: "status",
            div { class: "flex flex-col gap-1",
                h2 { class: TITLE, "kilat writes your email" }
                p { class: NOTE, "{line}. It takes less than a minute" }
            }
            div { aria_hidden: true, ShowLoadingRows {} }
        }
    }
}

#[component]
fn ShowCountry(title: String, work: EmailWork, on_close: EventHandler<()>) -> Element {
    let is_busy = work.attempt.is_running();
    rsx! {
        div { class: BODY,
            div { class: "flex flex-col gap-1",
                h2 { class: TITLE, "Is {title} in the US?" }
                p { class: NOTE, "kilat found no US address on their website. For now, kilat writes only to companies in the US" }
            }
            ShowProblemBox { attempt: work.attempt }
            div { class: "flex flex-col gap-2",
                button { r#type: "button", class: MAIN, disabled: is_busy, onclick: move |_| work.on_write.call(true), "Yes, write the email" }
                button { r#type: "button", class: SECOND, disabled: is_busy, onclick: move |_| on_close.call(()), "No, or I do not know" }
            }
        }
    }
}

#[component]
fn ShowFailed(desk: EmailDesk, work: EmailWork) -> Element {
    let problem = desk
        .find_open_email()
        .and_then(|email| email.problem.clone());
    let is_new = problem.is_none();
    let turn = format_turn(desk.get_turn());
    let text = problem.unwrap_or_else(|| format_new_line(&desk));
    rsx! {
        div { class: BODY,
            div { class: "flex flex-col gap-1",
                h2 { class: TITLE, "Your {turn}" }
                p { class: NOTE, "{text}" }
            }
            ShowProblemBox { attempt: work.attempt }
            button { r#type: "button", class: MAIN, disabled: work.attempt.is_running(), onclick: move |_| work.on_write.call(false),
                if is_new { "Write the {turn}" } else { "Try again" }
            }
        }
    }
}
