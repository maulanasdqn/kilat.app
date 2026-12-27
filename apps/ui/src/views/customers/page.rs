use dioxus::prelude::*;

use crate::api::customer_types::load_customers;
use crate::api::customer_types::CustomerPage;
use crate::api::customer_types::CustomerStep;
use crate::api::customer_types::StepCount;
use crate::api::session::use_api;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::customers::lost_people::ShowLostPeople;
use crate::views::customers::words;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;

const MONTH_LINK: &str = "inline-flex min-h-11 items-center gap-2 hover:underline";

#[component]
pub fn ShowCustomers(month: String) -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-[40rem] flex-col gap-6",
            for month in [month] {
                ShowMonth { key: "{month}", month }
            }
        }
    }
}

#[component]
fn ShowMonth(month: String) -> Element {
    let page = use_api(move || load_customers(month.clone()));
    let content = match &*page.read() {
        None => rsx! {
            h1 { class: TITLE, "New customers" }
            ShowLoadingRows {}
        },
        Some(Err(error)) => rsx! {
            h1 { class: TITLE, "New customers" }
            ShowErrorText { error: error.clone() }
        },
        Some(Ok(page)) => rsx! { ShowMonthPage { page: page.clone() } },
    };
    content
}

#[component]
fn ShowMonthPage(page: CustomerPage) -> Element {
    let title = words::format_title(&page);
    let detail = words::format_detail(&page);
    let has_people = words::has_new_people(&page);
    rsx! {
        ShowMonthLinks { page: page.clone() }
        div { class: "flex flex-col gap-1",
            h1 { class: TITLE, "{title}" }
            if has_people {
                p { class: "text-base leading-6 text-foreground/80", "{detail}" }
            }
        }
        if has_people {
            ShowSteps { steps: page.steps.clone() }
        }
        if let Some(loss) = page.loss {
            ShowLoss { loss, month: page.month.clone() }
        }
        ShowMoney { page }
    }
}

#[component]
fn ShowMonthLinks(page: CustomerPage) -> Element {
    let open = words::format_month_name(&page.month);
    rsx! {
        nav { class: "grid grid-cols-3 items-center text-base", aria_label: "Months",
            div { class: "justify-self-start font-semibold text-foreground",
                if let Some(month) = page.previous {
                    Link { to: Route::Customers { month: month.clone() }, class: MONTH_LINK,
                        ShowIcon { name: IconName::ArrowLeft, class: "size-4" }
                        {words::format_month_name(&month)}
                    }
                }
            }
            p { class: "text-center font-semibold text-foreground", aria_current: "true", "{open}" }
            div { class: "justify-self-end text-muted-foreground",
                if let Some(month) = page.next {
                    Link { to: Route::Customers { month: month.clone() }, class: MONTH_LINK, {words::format_month_name(&month)} }
                }
            }
        }
    }
}

#[component]
fn ShowSteps(steps: Vec<StepCount>) -> Element {
    let all = steps.first().map_or(0, |row| row.count);
    rsx! {
        ol { class: "flex flex-col gap-4",
            for row in steps {
                li { key: "{row.step:?}", class: "flex flex-col gap-1.5",
                    div { class: "flex items-baseline justify-between gap-4 text-base text-foreground",
                        span { {words::format_step(row.step)} }
                        span { class: "font-semibold", "{row.count}" }
                    }
                    ShowStepBar { row, all }
                }
            }
        }
    }
}

#[component]
fn ShowStepBar(row: StepCount, all: i64) -> Element {
    let percent = words::build_percent(row.count, all);
    let color = if row.step == CustomerStep::Paid {
        "bg-bolt"
    } else {
        "bg-foreground/45"
    };
    rsx! {
        div { class: "h-2 w-full", aria_hidden: true,
            div { class: "h-full rounded-full {color}", style: "width: {percent}%" }
        }
    }
}

#[component]
fn ShowLoss(loss: StepCount, month: String) -> Element {
    let mut is_open = use_signal(|| false);
    let label = words::format_list_label(loss.count);
    let title = words::format_loss_title(loss.step);
    let text = words::format_loss(loss);
    rsx! {
        section { class: "flex flex-col gap-3 rounded-lg bg-muted p-4",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold leading-6 text-foreground", "{title}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{text}" }
            }
            button { r#type: "button", class: SECOND, onclick: move |_| is_open.set(true), "{label}" }
        }
        if is_open() {
            ShowLostPeople { month, title: text, on_close: move |()| is_open.set(false) }
        }
    }
}

#[component]
fn ShowMoney(page: CustomerPage) -> Element {
    let month = words::format_month_name(&page.month);
    rsx! {
        section { class: "flex flex-col gap-2",
            h2 { class: "text-xl font-semibold leading-7 text-foreground", "All customers in {month}" }
            dl { class: "divide-y divide-border",
                for (name , sum) in words::list_money_rows(&page) {
                    div { key: "{name}", class: "flex min-h-12 items-center justify-between gap-4 text-base",
                        dt { class: "text-foreground/80", "{name}" }
                        dd { class: "font-semibold text-foreground", "{sum}" }
                    }
                }
            }
        }
    }
}
