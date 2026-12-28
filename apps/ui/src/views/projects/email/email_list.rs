use dioxus::prelude::*;

use crate::api::card_emails::load_email_list;
use crate::api::card_emails::EmailList;
use crate::api::card_emails::EmailRow;
use crate::api::card_emails::MissingAddress;
use crate::api::project_calls::load_board;
use crate::api::project_types::Board;
use crate::api::session::use_api;
use crate::browser::wait_for_return;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::projects::contact_sheets::ShowContactSheet;
use crate::views::projects::desk::install_desk;
use crate::views::projects::desk::use_desk;
use crate::views::projects::email::contact::EMAIL_TURNS;
use crate::views::projects::email::email_page::ShowEmailPage;
use crate::views::projects::email::list_words::format_list_title;
use crate::views::projects::email::list_words::format_names;
use crate::views::projects::email::list_words::format_row_detail;
use crate::views::projects::filter::BoardFilter;
use crate::views::publish::TITLE;
use crate::views::waiting::move_focus_later;

const LIST_ID: &str = "email-list";
const ROW: &str = "flex items-center gap-4 border-b border-border py-4 text-left \
    text-[0.9375rem] leading-[1.375rem]";
const NAME: &str = "text-base font-semibold leading-6 text-foreground";

#[derive(Clone, PartialEq, Eq)]
enum OpenSheet {
    Email(String),
    Address(String),
}

#[component]
pub fn ShowEmails(id: String) -> Element {
    let wanted = id.clone();
    let answer = use_api(move || load_board(wanted.clone()));
    let found = answer.read().clone();
    let name = match &found {
        Some(Ok(board)) => board.project.name.clone(),
        _ => "Project".to_string(),
    };
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            ShowBackLink { to: Route::Project { id, filter: BoardFilter::default() }, label: name }
            match found {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorCard { error } },
                Some(Ok(board)) => rsx! { ShowBoardEmails { key: "{board.project.id}", board } },
            }
        }
    }
}

#[component]
fn ShowBoardEmails(board: Board) -> Element {
    let project_id = board.project.id.clone();
    install_desk(board, BoardFilter::default());
    let mut open = use_signal(|| None::<OpenSheet>);
    let mut answer = use_api(move || {
        let _ = EMAIL_TURNS.read();
        let id = project_id.clone();
        async move { load_email_list(&id).await }
    });
    use_future(move || async move {
        loop {
            wait_for_return().await;
            if open.peek().is_none() {
                answer.restart();
            }
        }
    });
    let close = move |()| {
        open.set(None);
        answer.restart();
        move_focus_later(LIST_ID);
    };
    let found = answer.read().clone();
    rsx! {
        match found {
            None => rsx! { ShowLoadingRows {} },
            Some(Err(error)) => rsx! { ShowErrorCard { error } },
            Some(Ok(list)) => rsx! { ShowList { list, on_open: move |sheet| open.set(Some(sheet)) } },
        }
        if let Some(sheet) = open() {
            ShowOpenSheet { sheet, on_close: close }
        }
    }
}

#[component]
fn ShowOpenSheet(sheet: OpenSheet, on_close: EventHandler<()>) -> Element {
    let desk = use_desk();
    let find = |id: &str| desk.board.read().find_card(id).cloned();
    let (card, is_address) = match &sheet {
        OpenSheet::Email(id) => (find(id), false),
        OpenSheet::Address(id) => (find(id), true),
    };
    match card {
        Some(card) if is_address => rsx! { ShowContactSheet { card, on_close } },
        Some(card) => rsx! { ShowEmailPage { card, on_close } },
        None => rsx! {},
    }
}

#[component]
fn ShowList(list: EmailList, on_open: EventHandler<OpenSheet>) -> Element {
    let count = list.emails.len();
    let line = if count == 0 {
        "An email shows here when it is ready, or on the day of its follow-up"
    } else {
        "Read each one, then send it from your own address"
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h1 { id: LIST_ID, tabindex: "-1", class: "{TITLE} outline-none", "{format_list_title(count)}" }
            p { class: "text-base leading-6 text-foreground/85", "{line}" }
        }
        if count > 0 || !list.missing.is_empty() {
            div { class: "flex flex-col [overflow-wrap:anywhere]",
                for row in list.emails {
                    ShowEmailRow { key: "{row.card_id}", row, on_open }
                }
                for row in list.missing {
                    ShowMissing { key: "{row.card_id}", row, on_open }
                }
            }
        }
        if !list.closed.is_empty() {
            div { class: "rounded-lg bg-muted p-4 [overflow-wrap:anywhere]",
                p { class: NAME, "{format_names(&list.closed)} said no" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/85", "kilat writes no more emails for them" }
            }
        }
    }
}

#[component]
fn ShowEmailRow(row: EmailRow, on_open: EventHandler<OpenSheet>) -> Element {
    let desk = use_desk();
    let currency = desk.get_project().currency;
    let look = if row.turn > 1 {
        "text-brand"
    } else {
        "text-muted-foreground"
    };
    let subject = row.subject.clone();
    let subject = subject.unwrap_or_else(|| "Tap here and kilat writes it".to_string());
    let id = row.card_id.clone();
    rsx! {
        button { r#type: "button", class: "group {ROW} cursor-pointer", aria_haspopup: "dialog", onclick: move |_| on_open.call(OpenSheet::Email(id.clone())),
            span { class: "flex min-w-0 flex-1 flex-col",
                span { class: "{NAME} underline-offset-4 group-hover:underline", "{row.title}" }
                span { class: "text-foreground/85", "{subject}" }
                span { class: look, "{format_row_detail(&row, &currency)}" }
            }
            ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0 text-muted-foreground" }
        }
    }
}

#[component]
fn ShowMissing(row: MissingAddress, on_open: EventHandler<OpenSheet>) -> Element {
    let id = row.card_id.clone();
    rsx! {
        div { class: ROW,
            div { class: "flex min-w-0 flex-1 flex-col items-start",
                p { class: NAME, "{row.title}" }
                p { class: "text-foreground/85", "This card has no email address" }
                button { r#type: "button", class: "-mb-2.5 min-h-11 cursor-pointer font-semibold text-foreground underline underline-offset-4", aria_haspopup: "dialog", onclick: move |_| on_open.call(OpenSheet::Address(id.clone())),
                    "Add an address"
                    span { class: "sr-only", " for {row.title}" }
                }
            }
        }
    }
}
