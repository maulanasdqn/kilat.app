use dioxus::prelude::*;

const WATCH_SCRIPT: &str = include_str!("key_watch.js");

pub fn install_key_watch() {
    use_effect(|| {
        let _ = document::eval(WATCH_SCRIPT);
    });
}
