use dioxus::prelude::*;

use crate::api::card_work::delete_news;
use crate::api::client::ApiError;
use crate::api::project_calls::delete_card;
use crate::api::project_calls::load_card;
use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectTemplate;
use crate::api::session::use_api;
use crate::ui::long_press::ShowLongPress;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::load_state::ShowErrorCard;
use crate::views::projects::board::ShowMoveSheet;
use crate::views::projects::card_head::ShowCardWords;
use crate::views::projects::card_head::ShowPanelHead;
use crate::views::projects::card_head::LINK;
use crate::views::projects::card_rows::CardEdit;
use crate::views::projects::card_rows::ShowCardRows;
use crate::views::projects::card_sheets::ShowContactSheet;
use crate::views::projects::card_sheets::ShowValueSheet;
use crate::views::projects::card_sheets::ShowWordSheet;
use crate::views::projects::choice_sheet::ShowChoiceSheet;
use crate::views::projects::day_sheet::ShowDaySheet;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::email::ShowEmailPage;
use crate::views::projects::email::ShowEmailPart;
use crate::views::projects::label_sheet::ShowLabelSheet;
use crate::views::projects::notes::ShowNotes;
use crate::views::projects::smaller::ShowSmaller;
use crate::views::projects::smaller_words::format_smaller_loss;
use crate::views::projects::words::get_card_words;

fn use_full_card(id: String) -> Resource<Result<(), ApiError>> {
    let desk = use_desk();
    use_api(move || {
        let (project_id, id) = (desk.board.peek().project.id.clone(), id.clone());
        async move {
            let card = load_card(&project_id, &id).await?;
            desk.save_card(card);
            let _ = delete_news(&project_id, &id).await;
            Ok(())
        }
    })
}

#[component]
pub fn ShowCardPanel(id: String) -> Element {
    let desk = use_desk();
    let mut edit = use_signal(|| None::<CardEdit>);
    let found = desk.board.read().find_card(&id).cloned();
    let Some(card) = found else {
        return rsx! {};
    };
    rsx! {
        ShowSheet { label: card.title.clone(), place: SheetPlace::Side, on_close: move |()| desk.close(),
            for card in [card.clone()] {
                ShowFullCard { key: "{card.id}", card, on_open: move |kind| edit.set(Some(kind)) }
            }
        }
        if let Some(kind) = edit() {
            ShowEditSheet { kind, card, on_close: move |()| edit.set(None) }
        }
    }
}

#[component]
fn ShowFullCard(card: ProjectCard, on_open: EventHandler<CardEdit>) -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let answer = use_full_card(card.id.clone());
    let answer = answer.read().clone();
    let is_loaded = answer == Some(Ok(()));
    rsx! {
        ShowPanelHead { card: card.clone() }
        div { class: "flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 pb-8 pt-3",
            ShowCardWords { card: card.clone(), is_loaded, on_open: move |()| on_open.call(CardEdit::Words) }
            if let Some(Err(error)) = answer {
                ShowErrorCard { error }
            }
            ShowCardRows { card: card.clone(), on_open }
            if project.template == ProjectTemplate::Sales {
                ShowContact { card: card.clone(), on_open: move |()| on_open.call(CardEdit::Contact), on_email: move |()| on_open.call(CardEdit::Email) }
            }
            ShowSmaller { card: card.clone() }
            if is_loaded {
                ShowNotes { id: card.id.clone() }
            }
            ShowDelete { card }
        }
    }
}

#[component]
fn ShowContact(
    card: ProjectCard,
    on_open: EventHandler<()>,
    on_email: EventHandler<()>,
) -> Element {
    let is_empty = card.contact.is_empty() && card.email.is_empty();
    rsx! {
        section { class: "flex flex-col gap-3",
            div { class: "flex items-center justify-between gap-3",
                h3 { class: "text-xl font-bold leading-7 text-foreground", "Contact" }
                button { r#type: "button", class: LINK, aria_label: if is_empty { "Add a contact" } else { "Change the contact" }, onclick: move |_| on_open.call(()), if is_empty { "Add" } else { "Change" } }
            }
            if !is_empty {
                div { class: "flex flex-col gap-3 rounded-lg bg-muted p-4 [overflow-wrap:anywhere]",
                    div {
                        if !card.contact.is_empty() {
                            p { class: "text-base font-semibold leading-6 text-foreground", "{card.contact}" }
                        }
                        if !card.email.is_empty() {
                            p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{card.email}" }
                        }
                    }
                    if !card.email.is_empty() {
                        for email in [card.email.clone()] {
                            ShowEmailPart { key: "{email}", card: card.clone(), on_open: on_email }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ShowDelete(card: ProjectCard) -> Element {
    let attempt = use_attempt();
    let desk = use_desk();
    let project = desk.get_project();
    let words = get_card_words(project.template);
    let sum = desk.board.read().count_smaller(&card.id);
    let start = move |()| {
        let (project_id, id) = (project.id.clone(), card.id.clone());
        let main = desk.board.peek().find_main(&card).cloned();
        attempt.start(async move {
            delete_card(&project_id, &id).await?;
            match main {
                Some(main) => desk.open(DeskSheet::Card(main.id)),
                None => desk.close(),
            }
            desk.remove_card(&id);
            Ok(())
        });
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowProblemBox { attempt }
            if let Some(sum) = sum {
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "If you delete it, {format_smaller_loss(sum.all)}" }
            }
            ShowLongPress { label: words.delete, class: "{LINK} -mx-2 self-start rounded-md px-2 text-foreground/85", disabled: attempt.is_running(), on_done: start }
        }
    }
}

#[component]
fn ShowEditSheet(kind: CardEdit, card: ProjectCard, on_close: EventHandler<()>) -> Element {
    match kind {
        CardEdit::Words => rsx! { ShowWordSheet { card, on_close } },
        CardEdit::Status => rsx! { ShowMoveSheet { id: card.id, on_close } },
        CardEdit::Day => rsx! { ShowDaySheet { card, on_close } },
        CardEdit::Value => rsx! { ShowValueSheet { card, on_close } },
        CardEdit::Labels => rsx! { ShowLabelSheet { card, on_close } },
        CardEdit::Email => rsx! { ShowEmailPage { card, on_close } },
        CardEdit::Contact => rsx! { ShowContactSheet { card, on_close } },
        CardEdit::Person | CardEdit::Priority => rsx! { ShowChoiceSheet { kind, card, on_close } },
    }
}
