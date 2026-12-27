use dioxus::prelude::*;

use crate::api::project_types::PartColor;
use crate::api::project_types::Project;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::projects::label_words::ShowDot;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PickOption {
    pub id: String,
    pub label: String,
    pub color: Option<PartColor>,
}

pub fn list_status_options(project: &Project, without: Option<&str>) -> Vec<PickOption> {
    let statuses = project.statuses.iter();
    let statuses = statuses.filter(|status| Some(status.id.as_str()) != without);
    let options = statuses.map(|status| PickOption {
        id: status.id.clone(),
        label: status.name.clone(),
        color: Some(status.color),
    });
    options.collect()
}

#[component]
pub fn ShowPickSheet(
    title: String,
    options: Vec<PickOption>,
    #[props(default)] chosen: String,
    #[props(default)] attempt: Option<Attempt>,
    on_choice: EventHandler<String>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        ShowSheet { label: title.clone(), place: SheetPlace::Front, on_close,
            ShowSheetHead { title, on_close }
            if let Some(attempt) = attempt {
                ShowProblemBox { attempt }
            }
            div { class: "flex flex-col",
                for option in options {
                    ShowPickRow { key: "{option.id}", is_chosen: option.id == chosen, option, on_choice }
                }
            }
        }
    }
}

#[component]
fn ShowPickRow(option: PickOption, is_chosen: bool, on_choice: EventHandler<String>) -> Element {
    let id = option.id.clone();
    rsx! {
        button { r#type: "button", class: "flex min-h-13 w-full cursor-pointer items-center gap-3 border-b border-border py-2 text-left text-base font-semibold text-foreground hover:bg-muted/60", aria_current: is_chosen,
            onclick: move |_| on_choice.call(id.clone()),
            if let Some(color) = option.color {
                ShowDot { color }
            }
            span { class: "min-w-0 flex-1 [overflow-wrap:anywhere]", "{option.label}" }
            if is_chosen {
                ShowIcon { name: IconName::Check, class: "size-5" }
            }
        }
    }
}
