use dioxus::prelude::*;

use crate::browser::reset_main_scroll;
use crate::browser::save_list_scroll;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[derive(Clone, Copy)]
struct PageVisits {
    count: Signal<usize>,
}

pub fn use_page_visits(path: &str) {
    let path = path.to_string();
    let mut visits = use_context_provider(|| PageVisits {
        count: Signal::new(0),
    });
    use_effect(save_list_scroll);
    use_effect(use_reactive!(|path| {
        if !path.is_empty() {
            reset_main_scroll();
            visits.count += 1;
        }
    }));
}

#[component]
pub fn ShowBackLink(to: Route, label: &'static str) -> Element {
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
        Link { to, onclick: start, onclick_only: true, class: "inline-flex w-fit items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground",
            ShowIcon { name: IconName::ArrowLeft }
            "{label}"
        }
    }
}
