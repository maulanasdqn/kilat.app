use dioxus::prelude::*;

use crate::api::result_types::PostLesson;
use crate::api::session::use_session;
use crate::route::Route;
use crate::views::create::build_start_route;
use crate::views::results::lesson_words::format_lesson_action;
use crate::views::results::lesson_words::format_lesson_line;
use crate::views::results::lesson_words::format_lesson_title;

const BUTTON: &str = "flex min-h-14 w-full shrink-0 items-center justify-center rounded-lg \
    bg-primary px-5 py-2 text-center text-[1.0625rem] font-semibold text-primary-foreground \
    hover:bg-primary/85 lg:min-h-12 lg:w-auto";

#[component]
pub fn ShowLesson(lesson: PostLesson) -> Element {
    let session = use_session();
    let can_write = session.can_write() && !session.is_brand_waiting();
    let to = match lesson.example_id.clone() {
        Some(id) => Route::LikePost { id },
        None => build_start_route(Some(lesson.opening)),
    };
    rsx! {
        section { aria_label: "What works for you", class: "flex flex-col gap-4 rounded-lg bg-muted p-4 lg:flex-row lg:items-center lg:justify-between lg:gap-6 lg:p-5",
            div { class: "flex min-w-0 flex-col gap-1",
                h2 { class: "text-xl font-bold leading-7 text-foreground", "{format_lesson_title(&lesson)}" }
                p { class: "text-base leading-6 text-foreground/80", "{format_lesson_line(&lesson)}" }
            }
            if can_write {
                Link { to, class: BUTTON, "{format_lesson_action(&lesson)}" }
            }
        }
    }
}
