use dioxus::prelude::*;

use crate::api::late_calls::load_late_posts;
use crate::api::late_calls::LatePost;
use crate::api::session::use_api;
use crate::layout::ShowBackLink;
use crate::route::Route;
use crate::views::load_state::ShowErrorText;
use crate::views::load_state::ShowLoadingRows;
use crate::views::publish::due::ShowUrgentPost;
use crate::views::publish::late_words::format_late_title;
use crate::views::publish::late_words::format_plan_again;
use crate::views::publish::post_loader::ShowPostTitle;
use crate::views::publish::post_loader::SECOND;

#[component]
pub fn ShowLateList() -> Element {
    let mut late = use_api(load_late_posts);
    let answer = late.read().clone();
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-6",
            ShowBackLink { to: Route::Publish {}, label: "Publish" }
            match answer {
                None => rsx! { ShowLoadingRows {} },
                Some(Err(error)) => rsx! { ShowErrorText { error } },
                Some(Ok(rows)) if rows.is_empty() => rsx! { ShowNoLate {} },
                Some(Ok(rows)) => rsx! { ShowEachLate { rows, on_change: move |()| late.restart() } },
            }
        }
    }
}

#[component]
pub fn ShowNoLate() -> Element {
    rsx! {
        ShowPostTitle { title: format_late_title(0) }
        Link { to: Route::Publish {}, class: SECOND, "See my week" }
    }
}

#[component]
fn ShowEachLate(rows: Vec<LatePost>, on_change: EventHandler<()>) -> Element {
    let count = rows.len();
    rsx! {
        div { class: "flex flex-col gap-1",
            ShowPostTitle { title: format_late_title(count) }
            p { class: "text-base leading-6 text-muted-foreground", "You posted one already? Open it, and say so there" }
        }
        for row in rows {
            ShowUrgentPost { key: "{row.post.id}", post: row.post, on_change }
        }
        Link { to: Route::LateDays {}, class: SECOND, "{format_plan_again(count)}" }
    }
}
