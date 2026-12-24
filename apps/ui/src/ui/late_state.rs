use dioxus::prelude::*;

pub fn save_state<T: 'static>(mut signal: Signal<T>, value: T) -> bool {
    signal.try_write().map(|mut state| *state = value).is_ok()
}
