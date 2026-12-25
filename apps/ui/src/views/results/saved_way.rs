use dioxus::prelude::*;

use crate::api::result_types::stop_question;
use crate::api::result_types::NextResult;
use crate::api::result_types::ResultNumbers;
use crate::api::result_types::SavedWay;
use crate::route::Route;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::create::ShowPostPicture;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::publish::MAIN;
use crate::views::publish::SECOND;
use crate::views::publish::TITLE;
use crate::views::results::next_words::format_way_next;
use crate::views::results::next_words::format_way_title;

const LINK: &str = "inline-flex min-h-11 shrink-0 cursor-pointer items-center text-base \
    font-semibold text-foreground underline underline-offset-4";
pub const TEXT_BUTTON: &str =
    "flex h-12 w-full cursor-pointer items-center justify-center text-base \
    font-semibold text-foreground hover:underline";

fn build_page(next: &NextResult) -> Route {
    Route::OneResult {
        id: next.post_id.clone(),
        turn: next.turn.clone(),
    }
}

#[component]
pub fn ShowSavedWay(
    way: SavedWay,
    numbers: ResultNumbers,
    line: String,
    on_look: EventHandler<()>,
) -> Element {
    let views = format_noun_count(numbers.views, "view");
    let next = way.next.clone();
    let navigator = navigator();
    let stop = move |_| {
        let next = next.clone();
        spawn(async move {
            let _ = stop_question(&next.post_id, &next.turn).await;
            let list = ListQuery::default();
            navigator.push(Route::Results { list });
        });
    };
    rsx! {
        div { class: "flex flex-col gap-6",
            div { role: "status", class: "flex items-center justify-between gap-4 rounded-lg bg-muted px-4 py-2",
                p { class: "min-w-0 text-base leading-6 text-foreground", "{views} saved" }
                button { r#type: "button", class: LINK, onclick: move |_| on_look.call(()), "Look at it" }
            }
            div { class: "flex flex-col gap-3",
                h1 { tabindex: "-1", class: "{TITLE} outline-none", "{format_way_title(&way)}" }
                ShowSteps { known: way.known, wanted: way.wanted }
                p { class: "text-base leading-6 text-muted-foreground", "{line}" }
            }
            ShowNextRow { next: way.next.clone() }
            ShowActionBar {
                ShowMainPart {
                    Link { to: build_page(&way.next), class: MAIN, "Add its numbers" }
                }
                button { r#type: "button", class: TEXT_BUTTON, onclick: stop, "Not now" }
            }
        }
    }
}

#[component]
fn ShowSteps(known: i64, wanted: i64) -> Element {
    rsx! {
        div { class: "flex items-center gap-2", aria_hidden: "true",
            for step in 0..wanted {
                div { key: "{step}", class: "h-2 flex-1 rounded", class: if step < known { "bg-brand" } else { "bg-foreground/20" } }
            }
        }
    }
}

#[component]
fn ShowNextRow(next: NextResult) -> Element {
    rsx! {
        div { class: "flex items-center gap-4 border-t border-border pt-5",
            ShowPostPicture { image: next.image_source(), class: "size-20" }
            div { class: "flex min-w-0 flex-1 flex-col gap-1",
                p { class: "text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{format_way_next(&next)}" }
                p { class: "break-words text-[1.0625rem] font-semibold leading-6 text-foreground", "{next.title}" }
            }
        }
    }
}

#[component]
pub fn ShowNextResult(next: NextResult) -> Element {
    let to = build_page(&next);
    rsx! {
        section { class: "flex flex-col gap-4", aria_label: "Next post",
            ShowNextRow { next }
            Link { to, class: SECOND, "Add its numbers" }
        }
    }
}
