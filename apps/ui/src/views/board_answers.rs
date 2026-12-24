use dioxus::prelude::*;

use crate::api::folder_types::BoardAnswer;
use crate::views::board_words::format_like_line;
use crate::views::board_words::list_comments;

#[component]
pub fn ShowAnswers(answers: Vec<BoardAnswer>) -> Element {
    if answers.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "flex flex-col gap-1 px-1",
            if let Some(likes) = format_like_line(&answers) {
                p { class: "text-[0.9375rem] font-semibold leading-6 text-foreground", "{likes}" }
            }
            for (place , (name , text)) in list_comments(&answers).into_iter().enumerate() {
                p { key: "{place}", class: "break-words text-[0.9375rem] leading-6 text-foreground",
                    span { class: "font-semibold", "{name}: " }
                    "{text}"
                }
            }
        }
    }
}
