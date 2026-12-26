use dioxus::prelude::*;

use crate::api::question_types::QuestionList;
use crate::api::question_types::WiderWord;
use crate::route::Route;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;

const OUTLINE: &str = "inline-flex h-12 items-center self-start rounded-lg border \
    border-foreground/40 px-5 text-base font-semibold text-foreground hover:bg-muted";

#[component]
pub fn ShowNoQuestions(list: QuestionList, search: Signal<String>) -> Element {
    let (title, detail) = list.format_empty(&search());
    let has_topics = !list.topics.is_empty();
    let ads = ListQuery::default();
    rsx! {
        div { role: "status", class: "flex flex-col gap-1 py-2",
            h2 { class: "text-lg font-bold leading-7 text-foreground [overflow-wrap:anywhere]", "{title}" }
            p { class: "text-base leading-6 text-muted-foreground", "{detail}" }
        }
        if !list.wider.is_empty() {
            ShowShorterWords { words: list.wider, search }
        } else if has_topics {
            Link { to: Route::Ads { list: ads }, class: OUTLINE, "See ads for your brand" }
        } else {
            Link { to: Route::Settings {}, class: OUTLINE, "Open settings" }
        }
    }
}

#[component]
fn ShowShorterWords(words: Vec<WiderWord>, mut search: Signal<String>) -> Element {
    rsx! {
        ul { class: "divide-y divide-border border-y border-border", aria_label: "Shorter words",
            for row in words {
                li { key: "{row.word}",
                    button { r#type: "button", class: "flex min-h-14 w-full items-center justify-between gap-4 text-left text-base hover:bg-muted/40", onclick: {
                            let word = row.word.clone();
                            move |_| search.set(word.clone())
                        },
                        span { class: "min-w-0 font-semibold text-foreground [overflow-wrap:anywhere]", "{row.word}" }
                        span { class: "shrink-0 text-muted-foreground", "{format_noun_count(row.questions, \"question\")}" }
                    }
                }
            }
        }
    }
}
