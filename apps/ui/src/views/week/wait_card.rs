use dioxus::prelude::*;

use crate::api::allowance_types::WriteStop;
use crate::api::idea_types::IdeaPage;
use crate::route::Route;
use crate::views::account::confirm_sheet::ShowSendAgain;
use crate::views::publish::MAIN;
use crate::views::week::card::LINE;
use crate::views::week::card::SECOND;
use crate::views::week::idea_words::format_card_label;
use crate::views::week::price_words::count_cards;
use crate::views::week::wait_words::format_all_label;
use crate::views::week::wait_words::format_split_line;
use crate::views::week::wait_words::format_split_title;
use crate::views::week::wait_words::format_wait_line;
use crate::views::week::wait_words::format_wait_title;

const LINK: &str = "inline-flex min-h-11 w-fit cursor-pointer items-center text-base \
    font-semibold text-foreground underline underline-offset-4 disabled:opacity-60";

#[component]
pub fn ShowWaitPart(
    page: IdeaPage,
    count: usize,
    has_link: bool,
    #[props(default)] has_bill_card: bool,
) -> Element {
    let posts = count.max(1);
    let title = format_wait_title(count, &page.wait);
    let line = format_wait_line(&page.wait);
    let has_way = page.wait.has_open_bill || page.wait.has_bigger_plan;
    let link = if has_way || page.wait.stop == Some(WriteStop::Email) {
        SECOND
    } else {
        MAIN
    };
    rsx! {
        div { class: "flex flex-col gap-1",
            h2 { class: "text-xl font-bold leading-7 text-foreground", "{title}" }
            p { class: LINE, "{line}" }
        }
        if page.wait.stop == Some(WriteStop::Email) {
            ShowEmailTurn {}
        } else if page.wait.has_open_bill {
            if !has_bill_card {
                Link { to: Route::LateBillPage {}, class: MAIN, "See the bill" }
            }
        } else if page.wait.has_bigger_plan {
            Link { to: Route::EmptyCredits { posts, post: String::new() }, class: MAIN, "Get credits today" }
        }
        if has_link && count > 0 {
            Link { to: Route::WeekIdeas {}, class: link, "{format_card_label(count)}" }
        }
    }
}

#[component]
fn ShowEmailTurn(#[props(default)] is_link: bool) -> Element {
    let mut note = use_signal(String::new);
    let class = if is_link { LINK } else { MAIN };
    rsx! {
        div { class: "flex flex-col gap-2",
            ShowSendAgain { label: "Send the email again", class, on_done: move |text| note.set(text) }
            p { role: "status", class: "text-base font-semibold leading-6 text-foreground empty:hidden", "{note}" }
        }
    }
}

#[component]
pub fn ShowIdeaSplit(page: IdeaPage, rows: Vec<bool>) -> Element {
    let count = rows.len();
    let open = page.count_open(&rows);
    let rest = count - open;
    let posts = count + count_cards(&rows);
    rsx! {
        div { class: "flex flex-col items-start gap-1 py-1",
            h2 { class: "text-base font-bold leading-6 text-foreground", "{format_split_title(&page, &rows[..open])}" }
            p { class: "text-[0.9375rem] leading-6 text-foreground/80", "{format_split_line(rest, &page)}" }
            if page.needs_email {
                ShowEmailTurn { is_link: true }
            } else if page.wait.has_open_bill {
                Link { to: Route::LateBillPage {}, class: LINK, "See the bill" }
            } else if page.wait.has_bigger_plan {
                Link { to: Route::EmptyCredits { posts, post: String::new() }, class: LINK, "{format_all_label(count)}" }
            }
        }
    }
}
