use dioxus::prelude::*;
use serde_json::json;

use crate::api::article_types::save_article;
use crate::api::article_types::ArticlePart;
use crate::api::post_types::Post;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::browser::wait_for_millis;
use crate::ui::sheet::SheetPlace;
use crate::ui::sheet::ShowSheet;
use crate::ui::sheet::ShowSheetHead;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::article::article_words::replace_part;
use crate::views::create::article::article_words::ArticlePlace;
use crate::views::create::AREA;

const SHEET_MILLIS: u32 = 300;
const SELECT_SCRIPT: &str = include_str!("select_words.js");
const LABEL: &str = "block text-base font-semibold text-foreground";

fn build_part_key(id: &str, place: ArticlePlace) -> String {
    match place {
        ArticlePlace::Title => format!("article:{id}:title"),
        ArticlePlace::Part(place) => format!("article:{id}:{place}"),
    }
}

fn read_part(post: &Post, place: ArticlePlace) -> ArticlePart {
    let words = post.build_article_words();
    match place {
        ArticlePlace::Title => ArticlePart {
            heading: words.title,
            text: String::new(),
        },
        ArticlePlace::Part(place) => words.parts.get(place).cloned().unwrap_or_default(),
    }
}

fn use_selected_words(wanted: String) {
    use_future(move || {
        let wanted = json!(wanted);
        async move {
            wait_for_millis(SHEET_MILLIS).await;
            let _ = document::eval(&format!("{SELECT_SCRIPT} select({wanted});"));
        }
    });
}

fn use_typed_part(key: &str, first: ArticlePart) -> Signal<ArticlePart> {
    let mut part = use_signal(|| first);
    let key = key.to_string();
    use_future(move || {
        let key = key.clone();
        async move {
            if let Some(stored) = load_words::<ArticlePart>(&key).await {
                part.set(stored);
            }
        }
    });
    part
}

fn format_save_label(part: &ArticlePart, is_title: bool) -> &'static str {
    if part.text.trim().is_empty() && !is_title {
        "Remove this part"
    } else {
        "Save the words"
    }
}

fn use_part_saver(
    (post, place): (&Post, ArticlePlace),
    key: &str,
    (attempt, on_change, on_close): (Attempt, EventHandler<Post>, EventHandler<()>),
) -> Callback<ArticlePart> {
    let (id, words) = (post.id.clone(), post.build_article_words());
    let key = key.to_string();
    use_callback(move |part: ArticlePart| {
        let (id, key) = (id.clone(), key.clone());
        let words = replace_part(&words, place, &part);
        attempt.start(async move {
            let changed = save_article(&id, &words).await?;
            delete_words(&key);
            on_close.call(());
            on_change.call(changed);
            Ok(())
        });
    })
}

#[component]
pub fn ShowPartSheet(
    post: Post,
    place: ArticlePlace,
    wanted: String,
    on_change: EventHandler<Post>,
    on_close: EventHandler<()>,
) -> Element {
    use_selected_words(wanted);
    let key = use_hook(|| build_part_key(&post.id, place));
    let part = use_typed_part(&key, read_part(&post, place));
    let attempt = use_attempt();
    let is_title = place == ArticlePlace::Title;
    let title = if is_title { "The title" } else { "This part" };
    let label = format_save_label(&part.read(), is_title);
    let on_save = use_part_saver((&post, place), &key, (attempt, on_change, on_close));
    let typed_key = key.clone();
    let cancel = move |_| {
        delete_words(&key);
        on_close.call(());
    };
    rsx! {
        ShowSheet { label: title, place: SheetPlace::Page, on_close,
            form { class: "flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-5 pb-6 pt-3", novalidate: true, onsubmit: move |event| { event.prevent_default(); on_save.call(part()); },
                ShowSheetHead { title, on_close }
                ShowPartFields { part, is_title, on_type: move |changed: ArticlePart| save_words(&typed_key, &changed) }
                ShowProblemBox { attempt }
                div { class: "flex flex-col gap-1",
                    ShowSubmitButton { label, is_running: attempt.is_running() }
                    button { r#type: "button", class: TEXT_LINK, onclick: cancel, "Cancel" }
                }
            }
        }
    }
}

#[component]
fn ShowPartFields(
    part: Signal<ArticlePart>,
    is_title: bool,
    on_type: EventHandler<ArticlePart>,
) -> Element {
    let mut set_part = move |changed: ArticlePart| {
        part.set(changed.clone());
        on_type.call(changed);
    };
    let label = if is_title { "Title" } else { "Heading" };
    rsx! {
        div { class: "space-y-2",
            label { r#for: "part-heading", class: LABEL, "{label}" }
            input { id: "part-heading", class: FIELD, r#type: "text", maxlength: 120, value: "{part.read().heading}",
                oninput: move |event| { let old = part.peek().clone(); set_part(ArticlePart { heading: event.value(), ..old }); } }
        }
        if !is_title {
            div { class: "flex min-h-0 flex-1 flex-col gap-2",
                label { r#for: "part-text", class: LABEL, "Text" }
                textarea { id: "part-text", class: "{AREA} min-h-56 flex-1", maxlength: 8000, value: "{part.read().text}",
                    oninput: move |event| { let old = part.peek().clone(); set_part(ArticlePart { text: event.value(), ..old }); } }
            }
        }
    }
}
