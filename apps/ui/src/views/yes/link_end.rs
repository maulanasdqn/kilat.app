use dioxus::prelude::*;

use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::yes::page::AskedStep;
use crate::views::yes::page::LastStep;
use crate::views::yes::reader::ShowOpenBrand;
use crate::views::yes::wish::ShowSmallPost;
use crate::views::yes::words::format_left_posts;
use crate::views::yes::words::format_link_end;
use crate::views::yes::words::format_wish_line;

const UNDO: &str = "min-h-11 w-fit cursor-pointer text-base font-semibold text-foreground \
    hover:underline disabled:opacity-60";

const LEFT: &str = "text-base leading-6 text-foreground";

#[component]
pub fn ShowLinkEnd(
    last: LastStep,
    left: usize,
    attempt: Attempt,
    on_undo: EventHandler<String>,
    on_next: EventHandler<()>,
) -> Element {
    let is_given = last.step == AskedStep::Given;
    let planner = last.row.planner.as_deref();
    let post = last.row.post.clone();
    let (title, line) = if is_given {
        ("You said yes", format_link_end(&post, planner))
    } else {
        ("Your note is on its way", format_wish_line(planner))
    };
    let id = post.id.clone();
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowOpenBrand {}
            h1 { tabindex: "-1", class: "{TITLE} outline-none", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{line}" }
        }
        ShowSmallPost { post }
        ShowProblemBox { attempt }
        if is_given {
            button { r#type: "button", class: UNDO, disabled: attempt.is_running(), onclick: move |_| on_undo.call(id.clone()), "Take back my yes" }
        }
        if left == 0 {
            p { class: LEFT, "{format_left_posts(left)}" }
        } else {
            div { class: "flex-1" }
            ShowActionBar {
                ShowMainPart {
                    p { class: "{LEFT} pb-3", "{format_left_posts(left)}" }
                    button { r#type: "button", class: MAIN, onclick: move |_| on_next.call(()), "Read the next post" }
                }
            }
        }
    }
}
