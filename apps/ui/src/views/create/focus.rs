use dioxus::prelude::*;

use crate::browser::move_lost_focus;
use crate::browser::move_to_field;
use crate::browser::wait_for_millis;

pub const WORDS_BUTTON: &str = "post-words";
const FIRST_FIELD: &str = "first-line";
const DRAW_MILLIS: u32 = 80;

pub fn use_end_focus(is_open: bool) {
    let mut had_work = use_signal(|| false);
    use_effect(use_reactive!(|is_open| {
        if *had_work.peek() && !is_open {
            move_lost_focus("");
        }
        had_work.set(is_open);
    }));
}

pub fn use_editor_focus(is_open: Signal<bool>) -> Signal<bool> {
    let mut had_editor = use_signal(|| false);
    use_effect(move || {
        let is_now = is_open();
        if is_now == *had_editor.peek() {
            return;
        }
        had_editor.set(is_now);
        spawn(async move {
            wait_for_millis(DRAW_MILLIS).await;
            if is_now {
                move_to_field(FIRST_FIELD);
            } else {
                move_lost_focus(WORDS_BUTTON);
            }
        });
    });
    had_editor
}

pub fn move_to_shown(name: &str) {
    let script = format!(
        "const all = [...document.querySelectorAll('[data-focus=\"{name}\"]')]; \
        all.find((field) => field.offsetParent)?.focus();"
    );
    let _ = document::eval(&script);
}
