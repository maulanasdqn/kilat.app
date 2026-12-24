use dioxus::prelude::*;

use crate::api::post_types::Post;
use crate::api::post_types::PostChange;
use crate::api::post_types::PostState;
use crate::api::word_store::build_wish_key;
use crate::api::word_store::delete_words;
use crate::api::word_store::load_words;
use crate::api::word_store::save_words;
use crate::api::word_store::StoredWish;
use crate::views::account::fields::FIELD;

pub fn save_sent_wish(id: &str, wish: Option<String>) {
    if let Some(text) = wish {
        let is_sent = true;
        save_words(&build_wish_key(id), &StoredWish { text, is_sent });
    }
}

pub fn use_wish_end(post: &Post) {
    let key = build_wish_key(&post.id);
    let is_ready = post.state == PostState::Ready;
    let has_problem = post.problem.is_some();
    use_effect(use_reactive!(|(is_ready, has_problem)| {
        let key = key.clone();
        spawn(async move {
            let stored = load_words::<StoredWish>(&key).await;
            let Some(wish) = stored.filter(|wish| wish.is_sent && is_ready) else {
                return;
            };
            if has_problem {
                let text = wish.text;
                save_words(
                    &key,
                    &StoredWish {
                        text,
                        is_sent: false,
                    },
                );
            } else {
                delete_words(&key);
            }
        });
    }));
}

#[component]
pub fn ShowWishForm(id: String, on_choice: EventHandler<(PostChange, Option<String>)>) -> Element {
    let mut wish = use_signal(String::new);
    let key = use_hook(|| build_wish_key(&id));
    let old_key = key.clone();
    use_future(move || {
        let key = old_key.clone();
        async move {
            let stored = load_words::<StoredWish>(&key).await.unwrap_or_default();
            if wish.peek().is_empty() {
                wish.set(stored.text);
            }
        }
    });
    let set_wish = move |event: FormEvent| {
        let text = event.value();
        wish.set(text.clone());
        let is_sent = false;
        save_words(&key, &StoredWish { text, is_sent });
    };
    let send = move |event: FormEvent| {
        event.prevent_default();
        let text = wish().trim().to_string();
        if !text.is_empty() {
            on_choice.call((PostChange::Wish, Some(text)));
        }
    };
    rsx! {
        form { class: "flex flex-col gap-3", onsubmit: send,
            div { class: "space-y-2",
                label { r#for: "wish", class: "block text-sm font-semibold text-foreground", "Say what to change" }
                input { id: "wish", class: FIELD, r#type: "text", maxlength: 300, value: "{wish}", oninput: set_wish }
            }
            button { r#type: "submit", class: "h-13 shrink-0 cursor-pointer rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "Change it" }
        }
    }
}
