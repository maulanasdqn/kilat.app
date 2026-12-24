use dioxus::prelude::*;

use crate::browser::load_list_scroll;
use crate::route::Route;
use crate::views::list_query::ListQuery;
use crate::views::paged_list::use_extra_controls;
use crate::views::paged_list::ListControls;

const FIRST_PAGE: i64 = 1;

#[derive(Clone, Copy)]
pub struct ListStart {
    pub view: &'static str,
    pub extra: &'static str,
    pub build_route: fn(ListQuery) -> Route,
}

impl ListStart {
    pub fn read_view(&self, list: &ListQuery) -> String {
        read_choice(&list.view, self.view)
    }

    pub fn read_extra(&self, list: &ListQuery) -> String {
        read_choice(&list.extra, self.extra)
    }
}

fn select_choice(text: String, initial: &str) -> String {
    if text == initial {
        return String::new();
    }
    text
}

fn read_choice(text: &str, initial: &str) -> String {
    if text.is_empty() {
        return initial.to_string();
    }
    text.to_string()
}

pub fn build_list_query(controls: &ListControls, start: &ListStart) -> ListQuery {
    ListQuery {
        view: select_choice((controls.source)(), start.view),
        search: (controls.search)(),
        page: Some((controls.page)()).filter(|page| *page > FIRST_PAGE),
        extra: select_choice((controls.extra)(), start.extra),
    }
}

fn set_controls(mut controls: ListControls, query: &ListQuery, start: &ListStart) {
    controls.source.set(start.read_view(query));
    controls.search.set(query.search.clone());
    controls.page.set(query.page.unwrap_or(FIRST_PAGE));
    controls.extra.set(start.read_extra(query));
}

pub fn use_address_controls(query: &ListQuery, start: ListStart) -> ListControls {
    let query = query.clone();
    let controls = use_extra_controls(start.view, start.extra.to_string());
    let mut written = use_signal(|| query.clone());
    use_hook(|| set_controls(controls, &query, &start));
    use_effect(use_reactive!(|query| {
        if *written.peek() != query {
            written.set(query.clone());
            set_controls(controls, &query, &start);
        }
    }));
    use_effect(move || {
        let current = build_list_query(&controls, &start);
        if *written.peek() != current {
            written.set(current.clone());
            navigator().replace((start.build_route)(current));
        }
    });
    controls
}

pub fn use_list_scroll(is_ready: bool) {
    let mut is_done = use_signal(|| false);
    use_effect(use_reactive!(|is_ready| {
        if is_ready && !*is_done.peek() {
            is_done.set(true);
            load_list_scroll();
        }
    }));
}
