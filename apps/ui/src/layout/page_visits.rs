use dioxus::prelude::*;

use crate::browser::move_to_title;
use crate::browser::open_page_place;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[derive(Clone, Copy)]
pub struct PageVisits {
    count: Signal<usize>,
}

impl PageVisits {
    pub fn open_last(self, to: Route) {
        if *self.count.peek() > 1 {
            navigator().go_back();
        } else {
            navigator().replace(to);
        }
    }
}

pub fn use_last_page() -> PageVisits {
    use_context()
}

pub fn use_page_visits(path: &str) {
    let path = path.to_string();
    let mut visits = use_context_provider(|| PageVisits {
        count: Signal::new(0),
    });
    use_effect(use_reactive!(|path| {
        if !path.is_empty() {
            open_page_place();
            visits.count += 1;
            if *visits.count.peek() > 1 {
                move_to_title();
            }
        }
    }));
}

#[component]
pub fn ShowBackLink(to: Route, label: String) -> Element {
    let visits = use_context::<PageVisits>();
    let target = to.clone();
    let start = move |_| {
        if *visits.count.peek() > 1 {
            navigator().go_back();
        } else {
            navigator().push(target.clone());
        }
    };
    rsx! {
        Link { to, onclick: start, onclick_only: true, class: "inline-flex w-fit items-center gap-2 py-2.5 text-base font-semibold text-foreground hover:underline",
            ShowIcon { name: IconName::ArrowLeft }
            "{label}"
        }
    }
}
