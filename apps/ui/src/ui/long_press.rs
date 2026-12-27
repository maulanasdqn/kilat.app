use dioxus::core::Task;
use dioxus::prelude::*;

use crate::browser::wait_for_millis;

const PRESS_MILLIS: u32 = 1200;
const PRESS_HINT: &str = "Press and hold";
const PRESS_KEEP: &str = "Keep holding";
const PRESS_BASE: &str = "press-button relative isolate cursor-pointer touch-manipulation select-none overflow-hidden disabled:cursor-not-allowed";

#[derive(Clone, Copy, PartialEq)]
enum PressState {
    Rest,
    Pressed,
    Hinted,
}

#[derive(Clone, Copy)]
struct LongPress {
    state: Signal<PressState>,
    task: Signal<Option<Task>>,
}

impl LongPress {
    fn start(mut self, is_disabled: bool, on_done: EventHandler<()>) {
        if is_disabled || *self.state.read() == PressState::Pressed {
            return;
        }
        self.state.set(PressState::Pressed);
        let mut state = self.state;
        let mut slot = self.task;
        let task = spawn(async move {
            wait_for_millis(PRESS_MILLIS).await;
            slot.set(None);
            state.set(PressState::Rest);
            on_done.call(());
        });
        self.task.set(Some(task));
    }

    fn stop(mut self) {
        let Some(task) = self.task.take() else {
            return;
        };
        task.cancel();
        self.state.set(PressState::Hinted);
    }
}

fn is_press_key(event: &KeyboardEvent) -> bool {
    matches!(event.key(), Key::Enter) || event.code() == Code::Space
}

fn start_key_press(
    event: &KeyboardEvent,
    press: LongPress,
    is_disabled: bool,
    on_done: EventHandler<()>,
) {
    if !is_press_key(event) || event.is_auto_repeating() {
        return;
    }
    event.prevent_default();
    press.start(is_disabled, on_done);
}

#[component]
pub fn ShowLongPress(
    label: String,
    #[props(default)] class: String,
    #[props(default)] disabled: bool,
    on_done: EventHandler<()>,
) -> Element {
    let press = LongPress {
        state: use_signal(|| PressState::Rest),
        task: use_signal(|| None),
    };
    let state = *press.state.read();
    let text = match state {
        PressState::Rest => label.clone(),
        PressState::Pressed => PRESS_KEEP.to_string(),
        PressState::Hinted => PRESS_HINT.to_string(),
    };
    rsx! {
        button {
            r#type: "button",
            class: "{PRESS_BASE} {class}",
            disabled,
            "data-pressed": state == PressState::Pressed,
            aria_label: "{label}. {PRESS_HINT}.",
            onpointerdown: move |_| press.start(disabled, on_done),
            onpointerup: move |_| press.stop(),
            onpointerleave: move |_| press.stop(),
            onpointercancel: move |_| press.stop(),
            oncontextmenu: move |event| event.prevent_default(),
            onkeydown: move |event| start_key_press(&event, press, disabled, on_done),
            onkeyup: move |event| if is_press_key(&event) { press.stop() },
            span { class: "press-fill", aria_hidden: "true" }
            span { class: "relative", "{text}" }
        }
    }
}
