use dioxus::prelude::*;

use crate::route::Route;
use crate::views::list_query::ListQuery;
use crate::views::paged_list::use_extra_controls;
use crate::views::paged_list::use_saved_place;
use crate::views::paged_list::use_shown_place;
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

    fn build_key(&self, list: &ListQuery) -> String {
        (self.build_route)(list.clone()).to_string()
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
        page: None,
        extra: select_choice((controls.extra)(), start.extra),
    }
}

fn set_controls(mut controls: ListControls, query: &ListQuery, start: &ListStart) {
    controls.source.set(start.read_view(query));
    controls.search.set(query.search.clone());
    controls.page.set(FIRST_PAGE);
    controls.extra.set(start.read_extra(query));
    controls.key.set(start.build_key(query));
}

pub fn use_address_controls(query: &ListQuery, start: ListStart) -> ListControls {
    let query = query.clone();
    let mut controls = use_extra_controls(start.view, start.extra.to_string());
    let mut written = use_signal(|| query.clone());
    let place = use_shown_place(&start.build_key(&query));
    use_hook(|| {
        set_controls(controls, &query, &start);
        if let Some(place) = place {
            controls.page.set(place.page);
        }
    });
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
            controls.key.set(start.build_key(&current));
            navigator().replace((start.build_route)(current));
        }
    });
    use_saved_place(controls);
    controls
}
