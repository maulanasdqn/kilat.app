use dioxus::core::Task;
use dioxus::prelude::*;

use crate::browser::wait_for_millis;
use crate::ui::sheet::{SheetPlace, ShowSheet};

const PRESS_MILLIS: u32 = 1200;
const CLOSE_MILLIS: u32 = 250;
const PRESS_BASE: &str = "press-button relative isolate cursor-pointer touch-manipulation select-none overflow-hidden disabled:cursor-not-allowed";
const CHOICE: &str = "flex min-h-14 w-full cursor-pointer items-center justify-center rounded-lg px-3 py-2 text-base font-semibold";

#[derive(Clone, Copy)]
struct LongPress {
    task: Signal<Option<Task>>,
    is_done: Signal<bool>,
    is_asked: Signal<bool>,
}

impl LongPress {
    fn start(mut self, is_disabled: bool, on_done: EventHandler<()>) {
        self.is_done.set(false);
        if is_disabled || self.task.peek().is_some() {
            return;
        }
        let task = spawn(async move {
            wait_for_millis(PRESS_MILLIS).await;
            self.task.set(None);
            self.is_done.set(true);
            on_done.call(());
        });
        self.task.set(Some(task));
    }

    fn stop(mut self) -> bool {
        let task = self.task.take();
        let is_short = task.is_some();
        if let Some(task) = task {
            task.cancel();
        }
        is_short
    }

    fn open_question(mut self) {
        self.stop();
        if !self.is_done.take() {
            self.is_asked.set(true);
        }
    }

    fn stop_key(self) {
        if self.stop() {
            self.open_question();
        }
    }
}

fn use_long_press() -> LongPress {
    LongPress {
        task: use_signal(|| None),
        is_done: use_signal(|| false),
        is_asked: use_signal(|| false),
    }
}

fn is_press_key(event: &KeyboardEvent) -> bool {
    matches!(event.key(), Key::Enter) || event.code() == Code::Space
}

fn start_key_press(
    event: &KeyboardEvent,
    press: LongPress,
    (is_disabled, on_done): (bool, EventHandler<()>),
) {
    if !is_press_key(event) {
        return;
    }
    event.prevent_default();
    if !event.is_auto_repeating() {
        press.start(is_disabled, on_done);
    }
}

#[component]
fn ShowPressQuestion(
    label: String,
    on_yes: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        ShowSheet { label: "{label}?", place: SheetPlace::Front, on_close,
            h2 { class: "break-words text-xl font-bold text-foreground", "{label}?" }
            div { class: "flex flex-col gap-3",
                button { r#type: "button", class: "{CHOICE} bg-primary text-primary-foreground hover:bg-primary/85", onclick: move |_| on_yes.call(()), "{label}" }
                button { r#type: "button", class: "{CHOICE} border border-foreground/40 text-foreground hover:bg-muted", onclick: move |_| on_close.call(()), "Go back" }
            }
        }
    }
}

#[component]
pub fn ShowLongPress(
    label: String,
    #[props(default)] class: String,
    #[props(default)] disabled: bool,
    on_done: EventHandler<()>,
) -> Element {
    let press = use_long_press();
    let mut is_asked = press.is_asked;
    let run = move |()| {
        is_asked.set(false);
        spawn(async move {
            wait_for_millis(CLOSE_MILLIS).await;
            on_done.call(());
        });
    };
    rsx! {
        button {
            r#type: "button",
            class: "{PRESS_BASE} {class}",
            disabled,
            "data-pressed": press.task.read().is_some(),
            onpointerdown: move |_| press.start(disabled, on_done),
            onpointerup: move |_| { press.stop(); },
            onpointerleave: move |_| { press.stop(); },
            onpointercancel: move |_| { press.stop(); },
            oncontextmenu: move |event| event.prevent_default(),
            onclick: move |_| press.open_question(),
            onkeydown: move |event| start_key_press(&event, press, (disabled, on_done)),
            onkeyup: move |event| if is_press_key(&event) {
                event.prevent_default();
                press.stop_key();
            },
            span { class: "press-fill", aria_hidden: "true" }
            span { class: "relative", "{label}" }
        }
        if is_asked() {
            ShowPressQuestion { label, on_yes: run, on_close: move |()| is_asked.set(false) }
        }
    }
}
