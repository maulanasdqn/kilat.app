use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::card_emails::save_email;
use crate::api::card_emails::EmailWords;
use crate::browser::wait_for_millis;
use crate::ui::toast::use_toasts;

const SAVE_MILLIS: u32 = 800;
const SUBJECT_SIZE: i64 = 120;
const TEXT_SIZE: i64 = 3000;
const PLAIN: &str = "w-full rounded bg-transparent text-base leading-6 text-foreground \
    outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-4 \
    focus-visible:ring-offset-muted";

pub fn use_word_save(pair: (String, String)) -> Callback<EmailWords> {
    let toasts = use_toasts();
    let turns = use_hook(|| Rc::new(Cell::new(0u32)));
    use_callback(move |words: EmailWords| {
        let turn = turns.get() + 1;
        turns.set(turn);
        let (turns, pair) = (turns.clone(), pair.clone());
        spawn_forever(async move {
            wait_for_millis(SAVE_MILLIS).await;
            let is_whole = !words.subject.trim().is_empty() && !words.text.trim().is_empty();
            if turns.get() != turn || !is_whole {
                return;
            }
            if let Err(error) = save_email((&pair.0, &pair.1), &words).await {
                toasts.show_error(&error, || {});
            }
        });
    })
}

#[component]
pub fn ShowEmailForm(
    address: String,
    words: Signal<EmailWords>,
    on_change: EventHandler<EmailWords>,
) -> Element {
    let mut save = move |change: EmailWords| {
        words.set(change.clone());
        on_change.call(change);
    };
    let shown = words();
    rsx! {
        div { class: "flex items-center justify-between gap-4 border-b border-border px-4 py-3",
            span { class: "text-[0.9375rem] text-muted-foreground", "To" }
            span { class: "min-w-0 text-[0.9375rem] font-semibold text-foreground [overflow-wrap:anywhere]", "{address}" }
        }
        label { class: "flex cursor-text flex-col gap-1 border-b border-border px-4 py-3",
            span { class: "text-[0.9375rem] text-muted-foreground", "Subject" }
            input { class: "{PLAIN} font-semibold", maxlength: SUBJECT_SIZE, value: "{shown.subject}",
                oninput: move |event| save(EmailWords { subject: event.value(), ..words() })
            }
        }
        div { class: "grid border-b border-border p-4 text-base leading-6",
            div { class: "invisible col-start-1 row-start-1 whitespace-pre-wrap [overflow-wrap:anywhere]", aria_hidden: true, "{shown.text} " }
            textarea { class: "{PLAIN} col-start-1 row-start-1 h-full resize-none overflow-hidden [overflow-wrap:anywhere]", aria_label: "Text of the email", maxlength: TEXT_SIZE, value: "{shown.text}",
                oninput: move |event| save(EmailWords { text: event.value(), ..words() })
            }
        }
    }
}
