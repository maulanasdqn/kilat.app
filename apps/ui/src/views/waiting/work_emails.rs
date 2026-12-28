use dioxus::prelude::*;

use crate::api::card_work::ProjectEmails;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::format_list_title;

#[component]
pub fn ShowWorkEmails(emails: Vec<ProjectEmails>) -> Element {
    if emails.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "flex flex-col gap-2", aria_label: "Emails to companies",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "Emails to companies" }
            div { class: "flex flex-col",
                for row in emails {
                    Link { key: "{row.project_id}", to: Route::ProjectEmails { id: row.project_id.clone() }, class: "group flex min-h-11 items-center gap-3 border-b border-border py-3 last:border-b-0",
                        span { class: "flex min-w-0 flex-1 flex-col gap-0.5 [overflow-wrap:anywhere]",
                            span { class: "text-base font-semibold leading-6 text-foreground underline-offset-4 group-hover:underline", "{format_list_title(row.count)}" }
                            span { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{row.name}" }
                        }
                        ShowIcon { name: IconName::ChevronRight, class: "size-5 shrink-0 text-muted-foreground" }
                    }
                }
            }
        }
    }
}
