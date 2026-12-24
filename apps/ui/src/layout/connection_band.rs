use dioxus::prelude::*;

use crate::api::client::is_answer_back;
use crate::api::connection::get_answer_time;
use crate::api::connection::get_wait_millis;
use crate::api::connection::read_loss;
use crate::api::connection::Loss;
use crate::browser::start_try;
use crate::browser::wait_for_try;
use crate::browser_time::load_local_time;
use crate::views::load_state::has_grey_list;

const TRYING: &str = "We keep trying";
const GREY_PAGE: &str = "This page opens when the connection is back";

pub fn install_connection_watch() {
    let is_lost = use_memo(|| read_loss().is_some());
    use_resource(move || {
        let is_lost = is_lost();
        async move {
            if !is_lost {
                return;
            }
            let mut tries = 0;
            loop {
                let is_early = wait_for_try(get_wait_millis(tries)).await;
                if is_answer_back().await {
                    return;
                }
                tries = if is_early { 0 } else { tries + 1 };
            }
        }
    });
}

#[component]
pub fn ShowConnectionBand() -> Element {
    let time = use_resource(|| async {
        read_loss()?;
        let time = get_answer_time();
        if time > 0.0 {
            load_local_time(time).await
        } else {
            None
        }
    });
    let Some(loss) = read_loss() else {
        return rsx! {};
    };
    let title = match loss {
        Loss::Connection => "No connection",
        Loss::Server => "kilat has a short break",
    };
    let detail = match &*time.read() {
        _ if has_grey_list() => GREY_PAGE.to_string(),
        Some(Some(time)) => format!("You see what we had at {time}. {TRYING}"),
        _ => TRYING.to_string(),
    };
    rsx! {
        div { role: "status", class: "flex shrink-0 items-center gap-3 border-t border-border bg-muted px-5 py-3",
            div { class: "min-w-0 flex-1",
                p { class: "text-base font-semibold text-foreground", "{title}" }
                p { class: "text-[0.9375rem] leading-[1.375rem] text-foreground/80", "{detail}" }
            }
            button { r#type: "button", class: "min-h-11 shrink-0 cursor-pointer px-1 text-base font-semibold text-foreground hover:underline", onclick: move |_| start_try(), "Try now" }
        }
    }
}
