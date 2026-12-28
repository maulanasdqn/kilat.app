use dioxus::prelude::*;

use crate::api::card_emails::load_email;
use crate::api::card_emails::save_no;
use crate::api::card_emails::write_email;
use crate::api::card_emails::EmailDesk;
use crate::api::card_emails::EmailWish;
use crate::api::project_types::ProjectCard;
use crate::api::session::use_api;
use crate::ui::long_press::ShowLongPress;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::card_head::LINK;
use crate::views::projects::desk::use_desk;
use crate::views::projects::email::email_words::find_email_turn;
use crate::views::projects::email::email_words::format_turn;
use crate::views::projects::email::email_words::EmailTurn;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

pub static EMAIL_TURNS: GlobalSignal<u32> = Signal::global(|| 0);

const NOTE: &str = "text-[0.9375rem] leading-[1.375rem] text-muted-foreground";

#[component]
pub fn ShowEmailPart(card: ProjectCard, on_open: EventHandler<()>) -> Element {
    let board = use_desk();
    let pair = (board.board.peek().project.id.clone(), card.id.clone());
    let answer = use_api(move || {
        let _ = EMAIL_TURNS.read();
        let pair = pair.clone();
        async move { load_email((&pair.0, &pair.1)).await }
    });
    let found = answer.read().clone();
    let desk = match found {
        None => return rsx! { div { class: "min-h-13" } },
        Some(Err(_)) => return rsx! { ShowOwnMail { email: card.email } },
        Some(Ok(desk)) => desk,
    };
    let turn = find_email_turn(&desk, (&board.get_project(), &card));
    match turn {
        EmailTurn::Closed => rsx! {
            p { class: NOTE, "They said no. kilat writes no more emails for them" }
        },
        EmailTurn::Abroad => rsx! {
            ShowOwnMail { email: card.email }
            p { class: NOTE, "For now, kilat writes emails only to companies in the US" }
        },
        EmailTurn::Own | EmailTurn::Sent => rsx! {
            ShowOwnMail { email: card.email.clone() }
            if desk.price.is_some() || desk.sent_count > 0 {
                ShowNoButton { id: card.id }
            }
        },
        EmailTurn::Next(turn) | EmailTurn::Open(turn) => rsx! {
            ShowKilatMail { id: card.id, desk, turn, on_open }
        },
    }
}

#[component]
fn ShowKilatMail(id: String, desk: EmailDesk, turn: i64, on_open: EventHandler<()>) -> Element {
    rsx! {
        if desk.find_open_email().is_some() {
            button { r#type: "button", class: MAIN, onclick: move |_| on_open.call(()), "Open the {format_turn(turn)}" }
        } else {
            ShowWriteButton { id: id.clone(), desk, turn, on_open }
        }
        if turn > 1 {
            ShowNoButton { id }
        }
    }
}

#[component]
fn ShowOwnMail(email: String) -> Element {
    rsx! {
        a { class: SECOND, href: "mailto:{email}", "Write an email" }
    }
}

#[component]
fn ShowWriteButton(id: String, desk: EmailDesk, turn: i64, on_open: EventHandler<()>) -> Element {
    let attempt = use_attempt();
    let board = use_desk();
    let price = desk.price.unwrap_or_default();
    let is_open = desk.postal_address.is_some() && !desk.must_ask_website;
    let start = move |_| {
        if !is_open {
            on_open.call(());
            return;
        }
        let pair = (board.board.peek().project.id.clone(), id.clone());
        attempt.start(async move {
            write_email((&pair.0, &pair.1), &EmailWish::default()).await?;
            on_open.call(());
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        button { r#type: "button", class: MAIN, disabled: attempt.is_running(), onclick: start, "Write the {format_turn(turn)}" }
        p { class: NOTE, "It uses {price} credits. You read it and send it" }
    }
}

#[component]
fn ShowNoButton(id: String) -> Element {
    let attempt = use_attempt();
    let desk = use_desk();
    let start = move |()| {
        let pair = (desk.board.peek().project.id.clone(), id.clone());
        attempt.start(async move {
            let card = save_no((&pair.0, &pair.1)).await?;
            desk.save_card(card);
            *EMAIL_TURNS.write() += 1;
            Ok(())
        });
    };
    rsx! {
        ShowProblemBox { attempt }
        ShowLongPress { label: "They said no", class: "{LINK} -mx-2 self-start rounded-md px-2 text-foreground/85", disabled: attempt.is_running(), on_done: start }
    }
}
