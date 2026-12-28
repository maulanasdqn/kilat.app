use dioxus::prelude::*;

use crate::api::card_emails::CardEmail;
use crate::api::card_emails::EmailDesk;
use crate::api::card_emails::EmailReason;
use crate::api::card_emails::EmailWish;
use crate::api::card_emails::EmailWords;
use crate::api::project_types::ProjectCard;
use crate::browser::copy_to_clipboard;
use crate::browser::wait_for_millis;
use crate::browser::wait_for_return;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::toast::use_toasts;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::card_head::LINK;
use crate::views::projects::card_rows::use_own_email;
use crate::views::projects::desk::use_desk;
use crate::views::projects::email::email_form::use_word_save;
use crate::views::projects::email::email_form::ShowEmailForm;
use crate::views::projects::email::email_page::EmailWork;
use crate::views::projects::email::email_page::BODY;
use crate::views::projects::email::email_words::build_mail_link;
use crate::views::projects::email::email_words::format_copied;
use crate::views::projects::email::email_words::format_reason;
use crate::views::projects::email::email_words::format_site;
use crate::views::projects::email::email_words::format_turn;
use crate::views::projects::email::sent_sheet::ShowSentSheet;
use crate::views::publish::MAIN;

const ASK_MILLIS: u32 = 1200;

#[component]
pub fn ShowReadyEmail(
    card: ProjectCard,
    desk: EmailDesk,
    work: EmailWork,
    on_close: EventHandler<()>,
) -> Element {
    let Some(email) = desk.find_open_email().cloned() else {
        return rsx! {};
    };
    let board = use_desk();
    let first = email.words.clone();
    let words = use_signal(|| first);
    let is_asked = use_signal(|| false);
    let on_change = use_word_save((board.board.peek().project.id.clone(), card.id.clone()));
    rsx! {
        div { class: BODY,
            div { class: "flex flex-col gap-1",
                h2 { class: "text-3xl font-bold leading-10 tracking-tight text-foreground", "Your {format_turn(email.turn)}" }
                p { class: "text-base leading-6 text-foreground/85", "Nothing goes out before you send it. Tap the words to change them" }
            }
            ShowOwnWords { email: email.clone(), words, on_change }
            if let Some(problem) = email.problem.clone() {
                p { class: "text-base leading-6 text-foreground", role: "status", "{problem}" }
            }
            div { class: "flex flex-col rounded-lg bg-muted",
                ShowEmailForm { address: email.address.clone(), words, on_change }
                if let Some(end) = desk.end.clone() {
                    ShowEnd { end, is_postal: work.is_postal }
                }
            }
            ShowReasons { reasons: email.reasons.clone(), turn: email.turn }
            ShowWriter { writer: email.writer.clone() }
        }
        ShowEmailButtons { email, end: desk.end.clone(), words, work, is_asked, on_change }
        if is_asked() {
            ShowSentSheet { card, follow_day: desk.follow_day, words, is_asked, on_close }
        }
    }
}

#[component]
fn ShowEnd(end: String, is_postal: Signal<bool>) -> Element {
    rsx! {
        div { class: "flex items-start gap-4 px-4 py-3 text-[0.9375rem] leading-[1.375rem] text-muted-foreground",
            p { class: "min-w-0 flex-1 [overflow-wrap:anywhere]", "{end}" }
            button { r#type: "button", class: "-my-3 min-h-11 shrink-0 cursor-pointer font-semibold text-foreground hover:underline", aria_label: "Change your postal address", onclick: move |_| is_postal.set(true), "Change" }
        }
    }
}

#[component]
fn ShowOwnWords(
    email: CardEmail,
    words: Signal<EmailWords>,
    on_change: EventHandler<EmailWords>,
) -> Element {
    let own = email.own_words.filter(|_| *words.read() == email.words);
    let Some(own) = own else {
        return rsx! {};
    };
    let start = move |_| {
        words.set(own.clone());
        on_change.call(own.clone());
    };
    rsx! {
        div { class: "flex flex-wrap items-center justify-between gap-x-3 rounded-lg bg-accent px-4 py-1",
            p { class: "text-base leading-6 text-foreground", role: "status", "This is a new email" }
            button { r#type: "button", class: "min-h-11 cursor-pointer text-base font-semibold text-foreground underline underline-offset-4", onclick: start, "Get my words back" }
        }
    }
}

#[component]
fn ShowWriter(writer: Option<String>) -> Element {
    let own_email = use_own_email();
    let Some(writer) = writer.filter(|writer| *writer != own_email) else {
        return rsx! {};
    };
    rsx! {
        p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground [overflow-wrap:anywhere]", "{writer} asked kilat for this email" }
    }
}

#[component]
fn ShowReasons(reasons: Vec<EmailReason>, turn: i64) -> Element {
    let new = if turn > 1 { "new " } else { "" };
    rsx! {
        section { class: "flex flex-col gap-3",
            h3 { class: "text-xl font-semibold leading-7 text-foreground", "Why these words" }
            if reasons.is_empty() {
                p { class: "text-base leading-6 text-foreground/85", "kilat found no {new}fact about this company, so the email says nothing about them" }
            }
            for reason in reasons {
                div { key: "{reason.text}", class: "flex items-start gap-3",
                    ShowIcon { name: IconName::Check, class: "mt-1 text-[#6fc08f]" }
                    div { class: "min-w-0 [overflow-wrap:anywhere]",
                        p { class: "text-base leading-6 text-foreground/85", "{format_reason(&reason)}" }
                        if let Some(link) = reason.link.clone() {
                            a { class: "inline-block py-0.5 text-[0.9375rem] font-semibold text-foreground underline underline-offset-4", href: "{link}", target: "_blank", rel: "noopener noreferrer", "{format_site(&link)}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowEmailButtons(
    email: CardEmail,
    end: Option<String>,
    words: Signal<EmailWords>,
    work: EmailWork,
    is_asked: Signal<bool>,
    on_change: EventHandler<EmailWords>,
) -> Element {
    let link = build_mail_link(&email.address, &words.read(), end.as_deref());
    let ask = move |_| {
        spawn(async move {
            wait_for_millis(ASK_MILLIS).await;
            is_asked.set(true);
        });
    };
    let write = move |_| {
        on_change.call(EmailWords::default());
        work.on_write.call(EmailWish {
            words: Some(words()),
            ..EmailWish::default()
        });
    };
    rsx! {
        div { class: "flex shrink-0 flex-col gap-2 border-t border-border px-5 py-3",
            ShowProblemBox { attempt: work.attempt }
            a { class: MAIN, href: "{link}", onclick: ask, "Open in my email app" }
            div { class: "flex flex-wrap justify-center gap-x-8",
                if email.can_write_again {
                    button { r#type: "button", class: LINK, disabled: work.attempt.is_running(), onclick: write, "Write it again" }
                }
                ShowCopy { words, end, is_asked }
            }
        }
    }
}

#[component]
fn ShowCopy(words: Signal<EmailWords>, end: Option<String>, is_asked: Signal<bool>) -> Element {
    let toasts = use_toasts();
    let copy = move |_| {
        copy_to_clipboard(&format_copied(&words.peek(), end.as_deref()));
        toasts.show(
            IconName::Copy,
            "You have the words. Paste them in your email",
        );
        spawn(async move {
            wait_for_return().await;
            is_asked.set(true);
        });
    };
    rsx! {
        button { r#type: "button", class: LINK, onclick: copy, "Copy the words" }
    }
}
