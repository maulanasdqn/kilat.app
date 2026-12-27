use dioxus::prelude::*;

use crate::api::project_calls::create_project;
use crate::api::project_types::ProjectDraft;
use crate::api::project_types::ProjectTemplate;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::ShowTextField;
use crate::views::projects::filter::BoardFilter;
use crate::views::projects::words::build_short_name;
use crate::views::projects::words::format_template_statuses;
use crate::views::projects::words::get_template_words;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;

const TEMPLATES: [ProjectTemplate; 2] = [ProjectTemplate::Sales, ProjectTemplate::Development];

#[component]
pub fn ShowNewProject() -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-lg flex-col gap-6",
            ShowBackLink { to: Route::Projects {}, label: "Projects" }
            ShowProjectForm {}
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct ProjectDesk {
    template: Signal<ProjectTemplate>,
    name: Signal<String>,
    short_name: Signal<String>,
    attempt: Attempt,
}

impl ProjectDesk {
    fn select_template(mut self, template: ProjectTemplate) {
        let (old, _) = get_template_words(*self.template.peek());
        let (new, _) = get_template_words(template);
        if *self.short_name.peek() == build_short_name(old) {
            self.short_name.set(build_short_name(new));
        }
        if *self.name.peek() == old {
            self.name.set(new.to_string());
        }
        self.template.set(template);
    }

    fn create(self) {
        let draft = ProjectDraft {
            name: (self.name)(),
            short_name: (self.short_name)(),
            template: (self.template)(),
        };
        let pages = navigator();
        self.attempt.start(async move {
            let project = create_project(&draft).await?;
            pages.replace(Route::Project {
                id: project.id,
                filter: BoardFilter::default(),
            });
            Ok(())
        });
    }
}

#[component]
pub fn ShowProjectForm() -> Element {
    let (first, _) = get_template_words(ProjectTemplate::Sales);
    let desk = ProjectDesk {
        template: use_signal(|| ProjectTemplate::Sales),
        name: use_signal(|| first.to_string()),
        short_name: use_signal(|| build_short_name(first)),
        attempt: use_attempt(),
    };
    let code = desk.short_name.read().trim().to_uppercase();
    rsx! {
        form { class: "flex flex-col gap-6",
            onsubmit: move |event| {
                event.prevent_default();
                desk.create();
            },
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "What is this project for?" }
            fieldset { class: "flex flex-col gap-3",
                legend { class: "sr-only", "Template" }
                for template in TEMPLATES {
                    ShowTemplate { key: "{template:?}", template, desk }
                }
            }
            div { class: "grid grid-cols-[1fr_6.5rem] gap-3",
                ShowTextField { id: "project-name", label: "Name", value: desk.name }
                ShowTextField { id: "project-short-name", label: "Short name", value: desk.short_name }
            }
            if !code.is_empty() {
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "Your first card gets the number {code}-1. You can change the statuses later" }
            }
            ShowProblemBox { attempt: desk.attempt }
            button { r#type: "submit", class: MAIN, disabled: desk.attempt.is_running(), "Start this project" }
        }
    }
}

#[component]
fn ShowTemplate(template: ProjectTemplate, desk: ProjectDesk) -> Element {
    let is_chosen = (desk.template)() == template;
    let (name, detail) = get_template_words(template);
    let look = if is_chosen {
        "border-foreground"
    } else {
        "border-transparent"
    };
    rsx! {
        label { class: "relative flex cursor-pointer flex-col gap-2 rounded-lg border-2 bg-muted p-4 focus-within:ring-2 focus-within:ring-ring {look}",
            input { class: "sr-only", r#type: "radio", name: "template", checked: is_chosen, onchange: move |_| desk.select_template(template) }
            span { class: "flex items-center justify-between gap-3 text-xl font-bold leading-7 text-foreground",
                "{name}"
                if is_chosen {
                    ShowIcon { name: IconName::Check, class: "size-5" }
                }
            }
            span { class: "text-base leading-6 text-foreground/85", "{detail}" }
            span { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{format_template_statuses(template)}" }
        }
    }
}
