use dioxus::prelude::*;

use crate::views::filter_sheet::build_choices;
use crate::views::filter_sheet::ShowFilterSheet;
use crate::views::filter_sheet::ShowSortList;
use crate::views::paged_list::ListControls;

pub const DEFAULT_SORT: &str = "ads";
const SORTS: [(&str, &str); 3] = [
    (DEFAULT_SORT, "Most ads"),
    ("running", "Longest running ad"),
    ("recent", "Last found"),
];

#[component]
pub fn ShowBrandSortSheet(controls: ListControls, on_close: EventHandler<()>) -> Element {
    let mut sort = use_signal(|| (controls.source)());
    let save = move |()| {
        controls.set_view(sort());
        on_close.call(());
    };
    rsx! {
        ShowFilterSheet { title: "Sort the brands", label: "Show the brands", on_save: save, on_clear: move |()| sort.set(DEFAULT_SORT.to_string()), on_close,
            ShowSortList { options: build_choices(&SORTS), selected: sort(), on_pick: move |picked| sort.set(picked) }
        }
    }
}
