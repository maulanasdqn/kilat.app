use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::project_calls::load_board;
use crate::api::project_types::Board;
use crate::api::project_types::CardTurn;
use crate::api::project_types::ProjectView;
use crate::api::session::use_api;
use crate::browser::move_lost_focus;
use crate::browser::wait_for_millis;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowLoadingRows;
use crate::views::projects::add_sheet::ShowAddSheet;
use crate::views::projects::address::use_address;
use crate::views::projects::card_panel::ShowCardPanel;
use crate::views::projects::choice_sheet::ShowOpenChoice;
use crate::views::projects::columns::ShowColumns;
use crate::views::projects::day_sheet::ShowOpenDay;
use crate::views::projects::desk::install_desk;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::discord::ShowDiscordLink;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::filter_bar::ShowFilterBar;
use crate::views::projects::filter_page::ShowFilterPage;
use crate::views::projects::filter_parts::format_board_sum;
use crate::views::projects::filter_parts::ShowSearch;
use crate::views::projects::list_view::ShowComputerList;
use crate::views::projects::live_board::use_live_board;
use crate::views::projects::many::ShowManyButton;
use crate::views::projects::many::ShowManyPage;
use crate::views::projects::menu::ShowProjectMenu;
use crate::views::projects::phone::ShowPhoneBoard;
use crate::views::projects::phone_list::ShowPhoneList;
use crate::views::projects::pick_sheet::list_status_options;
use crate::views::projects::pick_sheet::ShowPickSheet;
use crate::views::projects::view_switch::ShowViewSwitch;
use crate::views::projects::words::get_card_words;

const BUTTON: &str = "inline-flex h-11 shrink-0 cursor-pointer items-center gap-2 rounded-lg px-4 text-[0.9375rem] font-semibold";
const MANY: &str = "inline-flex h-11 shrink-0 cursor-pointer items-center gap-2 rounded-lg px-4 text-[0.9375rem] font-semibold border border-foreground/40 text-foreground hover:bg-muted";
const TOP_LINK: &str = "inline-flex min-h-11 items-center text-[0.9375rem] font-semibold text-foreground hover:underline";
const TALL: &str = "max-lg:min-h-[calc(100dvh-6.625rem)] sm:max-lg:min-h-[calc(100dvh-7.625rem)]";

#[component]
pub fn ShowProject(id: String, filter: BoardFilter) -> Element {
    let answer = use_api(move || load_board(id.clone()));
    let found = answer.read().clone();
    match found {
        None => rsx! { ShowLoadingRows {} },
        Some(Err(error)) => rsx! {
            ShowBackLink { to: Route::Projects {}, label: "Projects" }
            ShowErrorCard { error }
        },
        Some(Ok(board)) => rsx! { ShowBoard { key: "{board.project.id}", first: board, filter } },
    }
}

#[component]
fn ShowBoard(first: Board, filter: BoardFilter) -> Element {
    let desk = install_desk(first, filter.clone());
    use_live_board(desk);
    use_address(desk, &filter);
    let is_list = desk.get_view() == ProjectView::List;
    let sheet = (desk.sheet)();
    rsx! {
        div { class: "flex flex-col gap-4 {TALL}",
            ShowComputerHead {}
            ShowFilterBar {}
            ShowPhoneHead {}
            if is_list {
                ShowPhoneList {}
                ShowComputerList {}
            } else {
                ShowPhoneBoard {}
                ShowColumns {}
            }
        }
        match sheet {
            None => rsx! {},
            Some(DeskSheet::Add(status_id)) => rsx! { ShowAddSheet { status_id } },
            Some(DeskSheet::Card(id)) => rsx! { ShowCardPanel { id } },
            Some(DeskSheet::Move(id)) => rsx! { ShowMoveSheet { id, on_close: move |()| desk.close() } },
            Some(DeskSheet::Day(id)) => rsx! { ShowOpenDay { id } },
            Some(DeskSheet::Pick(id, kind)) => rsx! { ShowOpenChoice { id, kind } },
            Some(DeskSheet::Menu) => rsx! { ShowProjectMenu {} },
            Some(DeskSheet::Filter) => rsx! { ShowFilterPage {} },
            Some(DeskSheet::Many) => rsx! { ShowManyPage {} },
        }
    }
}

#[component]
fn ShowComputerHead() -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let project = &board.project;
    let first = project.statuses.first().map(|status| status.id.clone());
    let first = first.unwrap_or_default();
    rsx! {
        div { class: "hidden items-center gap-3 lg:flex",
                Link { to: Route::Projects {}, class: "py-2.5 text-[0.9375rem] font-medium text-muted-foreground hover:text-foreground", "Projects" }
                span { class: "text-muted-foreground", aria_hidden: true, "/" }
                ShowNameButton { name: project.name.clone(), look: "text-2xl" }
                div { class: "flex-1" }
                Link { to: Route::ProjectStatuses { id: project.id.clone() }, class: "{BUTTON} border border-foreground/40 text-foreground hover:bg-muted", "Statuses" }
                ShowDiscordLink { class: MANY }
                ShowManyButton { class: MANY }
                button { r#type: "button", class: "{BUTTON} bg-primary text-primary-foreground hover:bg-primary/85", aria_keyshortcuts: "C", onclick: move |_| desk.open(DeskSheet::Add(first.clone())),
                "{get_card_words(project.template).add}"
                span { class: "grid size-5 place-items-center rounded bg-primary-foreground/15 text-xs", aria_hidden: true, "C" }
            }
        }
    }
}

#[component]
fn ShowPhoneHead() -> Element {
    let desk = use_desk();
    let is_list = desk.get_view() == ProjectView::List;
    let board = desk.board.read();
    let project = &board.project;
    rsx! {
        div { class: "flex flex-col gap-1 lg:hidden",
            div { class: "flex items-center justify-between gap-3",
                ShowBackLink { to: Route::Projects {}, label: "Projects" }
                div { class: "flex gap-5",
                    ShowDiscordLink { class: TOP_LINK }
                    Link { to: Route::ProjectStatuses { id: project.id.clone() }, class: TOP_LINK, "Statuses" }
                }
            }
            div { class: "flex items-center justify-between gap-3",
                ShowNameButton { name: project.name.clone(), look: "text-3xl leading-10" }
                ShowViewSwitch {}
            }
            if !is_list {
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", role: "status", {format_board_sum(desk)} }
            }
            ShowPhoneSearch {}
        }
    }
}

#[component]
fn ShowPhoneSearch() -> Element {
    let desk = use_desk();
    let count = desk.build_view().filter.count_groups();
    let (look, text) = if count > 0 {
        let look = "border-primary bg-primary text-primary-foreground";
        (look, format!("Filter {count}"))
    } else {
        let look = "border-foreground/40 text-foreground";
        (look, "Filter".to_string())
    };
    rsx! {
        div { class: "flex gap-2 pt-3",
            ShowSearch { id: "phone-search", class: "h-11 min-w-0 flex-1 text-base" }
            button { r#type: "button", class: "{BUTTON} border {look}", aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Filter), "{text}" }
        }
    }
}

#[component]
fn ShowNameButton(name: String, look: &'static str) -> Element {
    let desk = use_desk();
    rsx! {
        h1 { class: "min-w-0 font-bold tracking-tight text-foreground {look}",
            button { r#type: "button", class: "flex min-h-11 max-w-full cursor-pointer items-center gap-2 text-left hover:underline", aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Menu),
                span { class: "min-w-0 [overflow-wrap:anywhere]", "{name}" }
                ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0 rotate-90 text-muted-foreground" }
            }
        }
    }
}

#[component]
pub fn ShowMoveSheet(id: String, on_close: EventHandler<()>) -> Element {
    let desk = use_desk();
    let board = desk.board.read();
    let Some(card) = board.find_card(&id).cloned() else {
        return rsx! {};
    };
    let old = card.status_id.clone();
    let on_choice = move |status_id: String| {
        on_close.call(());
        if status_id != old {
            let field = format!("status-{id}");
            spawn_forever(async move {
                wait_for_millis(400).await;
                move_lost_focus(&field);
            });
            desk.move_card(CardTurn {
                card_id: id.clone(),
                status_id,
                place: 0,
            });
        }
    };
    rsx! {
        ShowPickSheet { title: "Move {card.title}", options: list_status_options(&board.project, None), chosen: card.status_id, on_choice, on_close }
    }
}
