use std::collections::HashMap;

use dioxus::prelude::*;

use crate::api::project_types::ProjectCard;
use crate::api::project_types::ProjectStatus;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::projects::desk::use_desk;
use crate::views::projects::desk::Desk;
use crate::views::projects::label_words::ShowDot;
use crate::views::projects::words::format_value;

#[derive(Clone, Copy, PartialEq)]
pub struct OpenGroups(Signal<HashMap<String, bool>>);

#[derive(Clone, Debug, PartialEq)]
pub struct StatusGroup {
    pub status: ProjectStatus,
    pub cards: Vec<ProjectCard>,
    pub count: usize,
    pub is_open: bool,
}

pub fn use_open_groups() -> OpenGroups {
    OpenGroups(use_signal(HashMap::new))
}

impl OpenGroups {
    fn is_open(self, status: &ProjectStatus, has_match: bool) -> bool {
        let groups = self.0.read();
        let chosen = groups.get(&status.id).copied();
        chosen.unwrap_or(status.status_type.is_open() || has_match)
    }

    fn set_open(mut self, id: &str, is_open: bool) {
        self.0.write().insert(id.to_string(), is_open);
    }

    pub fn list_groups(self, desk: Desk) -> Vec<StatusGroup> {
        let is_filtered = desk.build_view().filter.is_on();
        let statuses = desk.get_project().statuses.into_iter();
        let groups = statuses.map(|status| {
            let (cards, count) = desk.list_shown(&status.id);
            let is_open = self.is_open(&status, is_filtered && !cards.is_empty());
            StatusGroup {
                cards: cards.into_iter().map(|(_, card)| card).collect(),
                status,
                count,
                is_open,
            }
        });
        groups.collect()
    }
}

fn format_group_count(shown: usize, count: usize) -> String {
    if shown == count {
        return count.to_string();
    }
    format!("{shown} of {count}")
}

#[component]
pub fn ShowGroupHead(group: StatusGroup, groups: OpenGroups) -> Element {
    let desk = use_desk();
    let currency = desk.get_project().currency;
    let value: i64 = group.cards.iter().filter_map(|card| card.value).sum();
    let count = format_group_count(group.cards.len(), group.count);
    let is_open = group.is_open;
    let turn = if is_open { "rotate-90" } else { "" };
    let id = group.status.id.clone();
    rsx! {
        h2 {
            button { r#type: "button", class: "flex min-h-11 w-full cursor-pointer items-center gap-2 rounded-lg bg-muted px-3 text-left text-[0.9375rem] lg:min-h-10", aria_expanded: is_open, onclick: move |_| groups.set_open(&id, !is_open),
                ShowIcon { name: IconName::ChevronRight, class: "size-4 shrink-0 text-muted-foreground {turn}" }
                ShowDot { color: group.status.color }
                span { class: "min-w-0 truncate font-semibold text-foreground", "{group.status.name}" }
                span { class: "flex-1 text-muted-foreground", "{count}" }
                if value > 0 {
                    span { class: "text-sm text-muted-foreground", "{format_value(value, &currency)}" }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "list_groups_tests.rs"]
mod tests;
