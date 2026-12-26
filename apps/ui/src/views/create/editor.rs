use std::future::Future;

use dioxus::prelude::*;

use crate::api::left_words::WordLine;
use crate::api::post_types::Post;
use crate::api::post_types::PostWords;
use crate::api::word_store::build_post_key;
use crate::api::word_store::load_words;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Problem;
use crate::views::account::attempt::ShowProblemBox;
use crate::views::account::fields::FIELD;
use crate::views::account::frame::ShowSubmitButton;
use crate::views::account::frame::TEXT_LINK;
use crate::views::create::card_picture::can_change_picture;
use crate::views::create::card_picture::ShowCardPicture;
use crate::views::create::focus::use_editor_focus;
use crate::views::create::focus::WORDS_BUTTON;
use crate::views::create::start::AREA;
use crate::views::create::word_saver::WordSaver;
use crate::views::text_language::find_text_language;

const MARK: &str = "border-l-2 border-warning pl-3";
const LABEL: &str = "block text-sm font-semibold text-foreground";

fn use_stored_editor(id: &str, mut is_open: Signal<bool>) {
    let mut had_editor = use_editor_focus(is_open);
    let id = id.to_string();
    use_future(move || {
        let key = build_post_key(&id);
        async move {
            if load_words::<PostWords>(&key).await.is_some() {
                had_editor.set(true);
                is_open.set(true);
            }
        }
    });
}

#[component]
pub fn ShowPostCard(
    post: Post,
    #[props(default)] marked: Vec<WordLine>,
    has_picture: bool,
    is_waiting: bool,
    is_locked: bool,
    is_open: Signal<bool>,
    is_late: Signal<bool>,
    on_change: EventHandler<Post>,
) -> Element {
    let words = post.words.clone();
    let mut changed = use_signal(|| None::<Post>);
    use_effect(move || {
        if let Some(post) = changed() {
            changed.set(None);
            on_change.call(post);
        }
    });
    use_stored_editor(&post.id, is_open);
    rsx! {
        div { class: "overflow-hidden rounded-lg bg-muted",
            if has_picture {
                ShowCardPicture { post: post.clone(), can_change: !is_waiting && !is_open() && can_change_picture(&post), on_change }
            }
            if is_open() && !is_locked {
                ShowEditor { post, is_late, changed, on_close: move |()| is_open.set(false) }
            } else {
                ShowCardWords { words, marked, is_locked, on_open: move |()| is_open.set(true) }
            }
        }
    }
}

#[component]
fn ShowCardWords(
    words: PostWords,
    marked: Vec<WordLine>,
    is_locked: bool,
    on_open: EventHandler<()>,
) -> Element {
    let lang = find_text_language(&words.build_text());
    let find = |line: WordLine| if marked.contains(&line) { MARK } else { "" };
    let look = if is_locked {
        "opacity-60"
    } else {
        "hover:bg-muted/70"
    };
    rsx! {
        button { id: WORDS_BUTTON, r#type: "button", class: "relative flex w-full cursor-pointer flex-col gap-3 p-5 text-left text-base leading-[1.625rem] text-foreground {look}", disabled: is_locked, onclick: move |_| on_open.call(()),
            if !words.first_line.is_empty() {
                span { class: "break-words text-lg font-bold leading-7 {find(WordLine::FirstLine)}", lang, "{words.first_line}" }
            }
            span { class: "whitespace-pre-line break-words {find(WordLine::Text)}", lang, "{words.text}" }
            if !words.last_line.is_empty() {
                span { class: "break-words font-bold {find(WordLine::LastLine)}", lang, "{words.last_line}" }
            }
            span { class: "sr-only", "Change the words" }
        }
    }
}

#[component]
fn ShowEditor(
    post: Post,
    is_late: Signal<bool>,
    changed: Signal<Option<Post>>,
    on_close: EventHandler<()>,
) -> Element {
    let attempt = use_attempt();
    let id = post.id.clone();
    let saver = use_hook(|| WordSaver::build(&post, is_late, changed));
    let start_words = use_hook(|| post.words.clone());
    let first = start_words.clone();
    let mut words = use_signal(move || first);
    let late = saver.clone();
    use_future(move || load_stored_words(build_post_key(&id), late.clone(), words));
    let writer = saver.clone();
    let on_words = use_callback(move |changed: PostWords| {
        words.set(changed.clone());
        writer.start(changed);
    });
    let (keeper, undoer) = (saver.clone(), saver);
    let save = move |event: FormEvent| {
        event.prevent_default();
        attempt.start(close_after(save_typed(keeper.clone(), words), on_close));
    };
    let undo = move |_| {
        let saving = save_start(undoer.clone(), start_words.clone());
        attempt.start(close_after(saving, on_close));
    };
    rsx! {
        form { class: "flex flex-col gap-4 p-5", onsubmit: save,
            ShowWordFields { words, on_words }
            ShowProblemBox { attempt }
            ShowSubmitButton { label: "Save the words", is_running: attempt.is_running() }
            button { r#type: "button", class: TEXT_LINK, onclick: undo, "Cancel" }
        }
    }
}

async fn load_stored_words(key: String, saver: WordSaver, mut words: Signal<PostWords>) {
    let Some(stored) = load_words::<PostWords>(&key).await else {
        return;
    };
    if !saver.has_change() {
        words.set(stored.clone());
        saver.start(stored);
    }
}

async fn save_typed(saver: WordSaver, words: Signal<PostWords>) -> Result<(), Problem> {
    if !saver.is_saved() {
        saver.save_now(&words()).await?;
    }
    Ok(())
}

async fn save_start(saver: WordSaver, words: PostWords) -> Result<(), Problem> {
    if saver.has_change() {
        saver.save_now(&words).await?;
    }
    Ok(())
}

async fn close_after(
    saving: impl Future<Output = Result<(), Problem>>,
    on_close: EventHandler<()>,
) -> Result<(), Problem> {
    saving.await?;
    on_close.call(());
    Ok(())
}

#[component]
fn ShowWordFields(words: ReadSignal<PostWords>, on_words: EventHandler<PostWords>) -> Element {
    let set_part = move |set: fn(&mut PostWords, String), value: String| {
        let mut changed = words();
        set(&mut changed, value);
        on_words.call(changed);
    };
    rsx! {
        div { class: "space-y-2",
            label { r#for: "first-line", class: LABEL, "First line" }
            input { id: "first-line", class: FIELD, r#type: "text", maxlength: 200, value: "{words.read().first_line}", oninput: move |event| set_part(|words, value| words.first_line = value, event.value()) }
        }
        div { class: "space-y-2",
            label { r#for: "post-text", class: LABEL, "Text" }
            textarea { id: "post-text", class: "{AREA} min-h-40", maxlength: 3000, value: "{words.read().text}", oninput: move |event| set_part(|words, value| words.text = value, event.value()) }
        }
        div { class: "space-y-2",
            label { r#for: "last-line", class: LABEL, "Last line" }
            input { id: "last-line", class: FIELD, r#type: "text", maxlength: 200, value: "{words.read().last_line}", oninput: move |event| set_part(|words, value| words.last_line = value, event.value()) }
        }
    }
}
