use dioxus::prelude::*;

use crate::api::sales_calls::add_company;
use crate::api::sales_calls::find_contact;
use crate::api::sales_calls::load_facts;
use crate::api::sales_calls::CompanyContact;
use crate::api::sales_calls::CompanyDraft;
use crate::api::sales_calls::ContactState;
use crate::api::sales_calls::SalesDesk;
use crate::api::sales_calls::SalesProject;
use crate::api::session::use_api;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::publish::MAIN;

use super::company_rows::CompanyField;
use super::company_rows::ShowCompanyRow;
use super::company_rows::ShowContactLine;
use super::company_rows::ShowKnownFacts;

const BODY: &str = "flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto px-5 pb-6 pt-4";
const PROJECT_FIELD: &str = "sales-project";
const TITLE: CompanyField = CompanyField {
    id: "sales-title",
    label: "Name",
    input_mode: "text",
};
const WEBSITE: CompanyField = CompanyField {
    id: "sales-website",
    label: "Website",
    input_mode: "url",
};
const EMAIL: CompanyField = CompanyField {
    id: "sales-email",
    label: "Email",
    input_mode: "email",
};

type AddedCard = (String, (String, i64));

fn build_unread() -> CompanyContact {
    CompanyContact {
        state: ContactState::Unread,
        address: None,
        page: None,
        page_url: None,
        has_refusal: false,
    }
}

fn use_contact(shop_id: String, mut email: Signal<String>) -> Resource<CompanyContact> {
    use_resource(move || {
        let id = shop_id.clone();
        async move {
            let answer = find_contact(&id).await;
            let contact = answer.unwrap_or_else(|_| build_unread());
            let is_empty = email.peek().is_empty();
            if let Some(address) = contact.address.clone().filter(|_| is_empty) {
                email.set(address);
            }
            contact
        }
    })
}

#[derive(Clone, Copy, PartialEq)]
struct CompanyForm {
    place: Signal<usize>,
    title: Signal<String>,
    website: Signal<String>,
    email: Signal<String>,
}

impl CompanyForm {
    fn build_draft(&self, project_id: String) -> CompanyDraft {
        CompanyDraft {
            project_id,
            title: (self.title)(),
            website: (self.website)(),
            email: (self.email)(),
        }
    }
}

fn use_company_form(desk: &SalesDesk) -> CompanyForm {
    CompanyForm {
        place: use_signal(|| 0),
        title: use_signal(|| desk.title.clone()),
        website: use_signal(|| desk.website.clone()),
        email: use_signal(String::new),
    }
}

#[component]
pub fn ShowSalesPage(
    shop_id: String,
    desk: SalesDesk,
    on_added: EventHandler<AddedCard>,
    on_close: EventHandler<()>,
) -> Element {
    let form = use_company_form(&desk);
    let attempt = use_attempt();
    let Some(project) = desk.projects.get((form.place)()).cloned() else {
        return rsx! {};
    };
    let (id, name) = (project.id, project.name);
    let save_id = shop_id.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let shop_id = save_id.clone();
        let draft = form.build_draft(id.clone());
        attempt.start(async move {
            let card = add_company(&shop_id, &draft).await?;
            on_added.call((card.title, (draft.project_id, card.number)));
            Ok::<(), Problem>(())
        });
    };
    let is_ready = !attempt.is_running() && !form.title.read().trim().is_empty();
    rsx! {
        ShowSheet { label: "Add {desk.title} to {name}", place: SheetPlace::Page, on_close,
            ShowBackButton { title: desk.title.clone(), on_close }
            form { class: BODY, onsubmit: save,
                ShowFormTitle { title: "Add {desk.title} to {name}" }
                ShowProjectChoice { projects: desk.projects, form }
                ShowCompanyRows { shop_id, form }
                ShowProblemBox { attempt }
                div { class: "flex flex-col gap-3",
                    button { r#type: "submit", class: MAIN, disabled: !is_ready, "Add to {name}" }
                    p { class: "text-center text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "kilat sends nothing. The company goes to {project.status}" }
                }
            }
        }
    }
}

#[component]
fn ShowBackButton(title: String, on_close: EventHandler<()>) -> Element {
    rsx! {
        div { class: "flex shrink-0 px-5 pt-3",
            button { r#type: "button", class: "inline-flex min-h-11 min-w-0 cursor-pointer items-center gap-2 text-base font-semibold text-foreground hover:underline", onclick: move |_| on_close.call(()),
                ShowIcon { name: IconName::ArrowLeft }
                span { class: "truncate", "{title}" }
            }
        }
    }
}

#[component]
fn ShowFormTitle(title: String) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-3xl font-bold leading-9 tracking-tight text-foreground [overflow-wrap:anywhere]", "{title}" }
            p { class: "text-base leading-6 text-foreground/85", "Check the words, then add the company to your board" }
        }
    }
}

#[component]
fn ShowProjectChoice(projects: Vec<SalesProject>, form: CompanyForm) -> Element {
    let mut place = form.place;
    if projects.len() < 2 {
        return rsx! {};
    }
    rsx! {
        div { class: "flex flex-col gap-2",
            label { r#for: PROJECT_FIELD, class: "text-[0.9375rem] font-semibold text-foreground", "Project" }
            select { id: PROJECT_FIELD, class: FIELD, onchange: move |event| place.set(event.value().parse().unwrap_or_default()),
                for (row, project) in projects.into_iter().enumerate() {
                    option { key: "{project.id}", value: "{row}", selected: row == place(), "{project.name}" }
                }
            }
        }
    }
}

#[component]
fn ShowCompanyRows(shop_id: String, form: CompanyForm) -> Element {
    let mut contact = use_contact(shop_id.clone(), form.email);
    let facts = use_api(move || {
        let id = shop_id.clone();
        async move { load_facts(&id).await }
    });
    let lines = facts.read().clone().and_then(Result::ok);
    let lines = lines.map(|facts| facts.lines).unwrap_or_default();
    let on_again = move |()| {
        contact.clear();
        contact.restart();
    };
    rsx! {
        div { class: "flex flex-col divide-y divide-border rounded-lg bg-muted",
            ShowCompanyRow { field: TITLE, value: form.title }
            ShowCompanyRow { field: WEBSITE, value: form.website }
            ShowCompanyRow { field: EMAIL, value: form.email,
                ShowContactLine { contact: contact.read().clone(), email: (form.email)(), on_again }
            }
            ShowKnownFacts { lines }
        }
    }
}
