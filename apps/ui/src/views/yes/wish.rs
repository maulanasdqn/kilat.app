use dioxus::prelude::*;

use crate::api::answer_news::AnswerNews;
use crate::api::post_types::Post;
use crate::api::post_way::use_post_way;
use crate::api::yes_calls::AskedPost;
use crate::browser::move_to_field;
use crate::ui::action_bar::ShowActionBar;
use crate::ui::action_bar::ShowMainPart;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::create::format_post_title;
use crate::views::create::ShowPostPicture;
use crate::views::create::AREA;
use crate::views::publish::MAIN;
use crate::views::publish::TITLE;
use crate::views::yes::actions::save_answer;
use crate::views::yes::words::format_planned_line;
use crate::views::yes::words::format_wish_line;

const FIELD_ID: &str = "owner-wish";
const TITLE_ID: &str = "owner-wish-title";

#[component]
pub fn ShowWish(
    row: AskedPost,
    on_news: EventHandler<AnswerNews>,
    on_close: EventHandler<()>,
    on_sent: EventHandler<Post>,
) -> Element {
    let mut text = use_signal(String::new);
    let attempt = use_attempt();
    use_effect(|| move_to_field(FIELD_ID));
    let (asked, way) = (row.clone(), use_post_way());
    let on_past = use_callback(move |news: AnswerNews| {
        let news = news.build_with_note(&text.peek());
        on_news.call(news);
    });
    let send = move |event: FormEvent| {
        event.prevent_default();
        let (row, way) = (asked.clone(), way.clone());
        attempt.start(async move {
            let answer = way.save_wish(&row.post, text.peek().trim()).await;
            let on_news = EventHandler::new(move |news| on_past.call(news));
            save_answer((way, row), answer, (on_news, on_sent)).await
        });
    };
    let is_empty = text.read().trim().is_empty();
    rsx! {
        ShowWishHead { row, on_close }
        form { class: "flex flex-1 flex-col gap-3", onsubmit: send,
            textarea { id: FIELD_ID, class: AREA, rows: 4, maxlength: 300, aria_labelledby: TITLE_ID, value: "{text}", oninput: move |event| text.set(event.value()) }
            div { class: "flex-1" }
            ShowActionBar {
                ShowProblemBox { attempt }
                ShowMainPart {
                    button { r#type: "submit", class: MAIN, disabled: is_empty || attempt.is_running(), "Send it" }
                }
            }
        }
    }
}

#[component]
fn ShowWishHead(row: AskedPost, on_close: EventHandler<()>) -> Element {
    let line = format_wish_line(&row);
    rsx! {
        button { r#type: "button", class: "min-h-11 w-fit cursor-pointer text-base font-semibold text-foreground hover:underline", onclick: move |_| on_close.call(()), "Back" }
        div { class: "flex flex-col gap-1",
            h1 { id: TITLE_ID, class: TITLE, "What should change?" }
            p { class: "text-base leading-6 text-muted-foreground [overflow-wrap:anywhere]", "{line}" }
        }
        ShowSmallPost { post: row.post }
    }
}

#[component]
pub fn ShowSmallPost(post: Post) -> Element {
    rsx! {
        div { class: "flex items-center gap-4 rounded-lg bg-muted p-4",
            ShowPostPicture { image: post.product.image_source(), class: "size-18" }
            div { class: "min-w-0 flex-1",
                p { class: "line-clamp-2 break-words text-base font-semibold leading-6 text-foreground", "{format_post_title(&post)}" }
                p { class: "text-[0.9375rem] leading-6 text-muted-foreground", "{format_planned_line(&post)}" }
            }
        }
    }
}
