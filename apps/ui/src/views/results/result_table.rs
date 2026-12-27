use dioxus::prelude::*;

use crate::api::result_types::ResultRow;
use crate::views::results::result_picture::ShowCardPicture;
use crate::views::results::result_rows::build_page;
use crate::views::results::result_rows::get_level_look;
use crate::views::results::result_rows::ShowLiveLink;
use crate::views::results::result_rows::ShowMissingNumbers;
use crate::views::results::result_rows::TITLE_LINK;
use crate::views::results::result_words::find_level;
use crate::views::results::result_words::format_known;
use crate::views::results::result_words::format_place_day;
use crate::views::results::result_words::UsualLevel;
use crate::views::results::result_words::EARLY;

const HEADS: [&str; 4] = ["Views", "Likes", "Comments", "Shares"];
const HEAD: &str = "py-3 pl-6 text-right text-[0.9375rem] font-semibold text-foreground";
const CELL: &str = "whitespace-nowrap py-3 pl-6 text-right text-base leading-6";

fn get_count_look(count: Option<i64>) -> &'static str {
    if count.is_some() {
        "text-foreground"
    } else {
        "text-muted-foreground"
    }
}

#[component]
pub fn ShowResultTable(rows: Vec<ResultRow>) -> Element {
    rsx! {
        table { class: "hidden w-full border-t border-border text-left lg:table",
            thead {
                tr { class: "border-b border-border",
                    th { scope: "col", class: "py-3 text-[0.9375rem] font-medium text-muted-foreground", "Post" }
                    for head in HEADS {
                        th { key: "{head}", scope: "col", class: HEAD, "{head}" }
                    }
                }
            }
            tbody { class: "divide-y divide-border",
                for row in rows {
                    ShowTableRow { key: "{row.post_id}{row.turn}", row }
                }
            }
        }
    }
}

#[component]
fn ShowTableRow(row: ResultRow) -> Element {
    let level = find_level(&row).map_or_else(|| EARLY.to_string(), UsualLevel::format_cell);
    rsx! {
        tr {
            th { scope: "row", class: "py-3 text-left font-normal",
                div { class: "flex items-center gap-4",
                    ShowCardPicture { card: row.card.clone(), image: row.image_source(), class: "size-14", is_small: true }
                    div { class: "min-w-0",
                        Link { to: build_page(&row), class: TITLE_LINK, "{row.title}" }
                        p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_place_day(&row)}" }
                        ShowLiveLink { row: row.clone() }
                    }
                }
            }
            if let Some(numbers) = row.numbers {
                td { class: CELL,
                    p { class: "font-semibold text-foreground", {format_known(Some(numbers.views))} }
                    p { class: "text-[0.9375rem] leading-6 {get_level_look(&row)}", "{level}" }
                }
                for (name , count) in [("likes", numbers.likes), ("comments", numbers.comments), ("shares", numbers.shares)] {
                    td { key: "{name}", class: "{CELL} {get_count_look(count)}", "{format_known(count)}" }
                }
            } else {
                td { class: CELL, colspan: 4, ShowMissingNumbers { row: row.clone() } }
            }
        }
    }
}
