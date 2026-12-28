use dioxus::prelude::*;

use crate::api::company_list::find_company;
use crate::api::project_types::ProjectTemplate;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::DeskSheet;
use crate::views::projects::words::get_card_words;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;

mod company_row;
mod found_list;
mod found_row;
mod website_form;

use company_row::CompanyRow;
use company_row::RowState;
use found_list::ShowFoundList;
use website_form::ShowWebsiteList;

const READERS: usize = 4;
const BODY: &str = "flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 pb-6 pt-4";
const TITLE: &str = "text-3xl font-bold leading-9 tracking-tight text-foreground";
const LINE: &str = "text-base leading-6 text-foreground/85";

type CompanyRows = Signal<Vec<CompanyRow>>;

async fn read_row(mut rows: CompanyRows, (project_id, place): (&str, usize)) {
    let website = rows.peek()[place].website.clone();
    let answer = find_company(project_id, &website).await;
    let mut rows = rows.write();
    let row = &mut rows[place];
    match answer {
        Ok(look) => row.save_look(look),
        Err(error) => row.state = RowState::build_failed(&error),
    }
}

fn start_reads(rows: CompanyRows, project_id: &str) {
    let count = rows.peek().len();
    for first in 0..READERS.min(count) {
        let id = project_id.to_string();
        spawn(async move {
            for place in (first..count).step_by(READERS) {
                read_row(rows, (&id, place)).await;
            }
        });
    }
}

#[component]
pub fn ShowManyButton(class: &'static str) -> Element {
    let desk = use_desk();
    if desk.get_project().template != ProjectTemplate::Sales {
        return rsx! {};
    }
    rsx! {
        button { r#type: "button", class, aria_label: "Add many companies", aria_haspopup: "dialog", onclick: move |_| desk.open(DeskSheet::Many),
            span { class: "lg:hidden", "Add many" }
            span { class: "max-lg:hidden", "Add many companies" }
        }
    }
}

#[component]
pub fn ShowAddBar(on_add: EventHandler<()>) -> Element {
    let words = get_card_words(use_desk().get_project().template);
    rsx! {
        ShowActionBar { class: "mt-auto gap-3",
            ShowMainPart {
                div { class: "flex gap-3",
                    div { class: "min-w-0 flex-1",
                        button { r#type: "button", class: MAIN, aria_keyshortcuts: "C", onclick: move |_| on_add.call(()), "{words.add}" }
                    }
                    div { class: "shrink-0", ShowManyButton { class: SECOND } }
                }
            }
        }
    }
}

#[component]
pub fn ShowManyPage() -> Element {
    let desk = use_desk();
    let project = desk.get_project();
    let mut rows = use_signal(Vec::<CompanyRow>::new);
    let id = project.id.clone();
    let on_start = move |websites: Vec<String>| {
        rows.set(websites.into_iter().map(CompanyRow::build).collect());
        start_reads(rows, &id);
    };
    let id = project.id.clone();
    let on_again = move |place: usize| {
        let id = id.clone();
        rows.write()[place].state = RowState::Waiting;
        spawn(async move { read_row(rows, (&id, place)).await });
    };
    let is_empty = rows.read().is_empty();
    rsx! {
        ShowSheet { label: "Add many companies", place: SheetPlace::Page, on_close: move |()| desk.close(),
            div { class: "flex shrink-0 px-5 pt-3",
                button { r#type: "button", class: "inline-flex min-h-11 min-w-0 cursor-pointer items-center gap-2 text-base font-semibold text-foreground hover:underline", onclick: move |_| desk.close(),
                    ShowIcon { name: IconName::ArrowLeft }
                    span { class: "truncate", "{project.name}" }
                }
            }
            if is_empty {
                ShowWebsiteList { on_start }
            } else {
                ShowFoundList { rows, on_again }
            }
        }
    }
}
