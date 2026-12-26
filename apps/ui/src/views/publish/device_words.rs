use dioxus::prelude::*;

const COMPUTER_WORDS: [(&str, &str); 4] = [
    ("Tap a picture", "Click a picture"),
    ("ost it from this phone", "ost it now"),
    ("ost it from your phone", "ost it yourself"),
    (" from your phone", ", and you post it"),
];

fn format_on_computer(text: &str) -> String {
    let start = text.to_string();
    let words = COMPUTER_WORDS.iter();
    words.fold(start, |text, (old, new)| text.replace(old, new))
}

#[component]
pub fn ShowDeviceWords(text: String) -> Element {
    let other = format_on_computer(&text);
    if other == text {
        return rsx! { "{text}" };
    }
    rsx! {
        span { class: "mouse:hidden", "{text}" }
        span { class: "hidden mouse:inline", "{other}" }
    }
}

#[cfg(test)]
#[path = "device_words_tests.rs"]
mod tests;
