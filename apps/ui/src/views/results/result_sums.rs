use dioxus::prelude::*;

use crate::api::result_types::ResultSum;
use crate::api::result_types::ResultSums;
use crate::views::results::result_words::format_known;
use crate::views::results::result_words::format_sum_line;

fn get_line_look(sum: &ResultSum) -> &'static str {
    if sum.change.is_some_and(|change| change > 0) {
        "text-brand"
    } else {
        "text-muted-foreground"
    }
}

#[component]
pub fn ShowResultSums(sums: ResultSums) -> Element {
    rsx! {
        dl { class: "grid grid-cols-2 gap-3 lg:grid-cols-4",
            for (name , sum) in sums.list_rows() {
                div { key: "{name}", class: "min-w-0 rounded-lg bg-muted p-4",
                    dt { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{name}" }
                    dd { class: "break-words font-bold leading-9 text-foreground", class: if sum.count.is_some() { "text-[1.75rem]" } else { "text-xl" }, "{format_known(sum.count)}" }
                    dd { class: "text-[0.9375rem] leading-5 {get_line_look(&sum)}", "{format_sum_line(&sum)}" }
                }
            }
        }
    }
}
