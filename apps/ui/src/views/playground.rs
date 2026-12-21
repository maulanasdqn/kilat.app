use dioxus::prelude::*;

use crate::ui::button::Button;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::input::Input;

#[component]
pub fn Playground() -> Element {
    let mut url = use_signal(String::new);
    let mut result = use_signal(|| Option::<String>::None);

    let submit = move |_| {
        let target = url.read().clone();
        if target.is_empty() {
            return;
        }
        result.set(Some(format!("Scrape submitted for: {target}")));
    };

    rsx! {
        div { class: "space-y-6",
            h2 { class: "text-2xl font-bold text-foreground", "Playground" }

            Card {
                CardHeader {
                    h3 { class: "text-lg font-semibold", "Submit Scrape" }
                }
                CardContent {
                    div { class: "flex gap-3",
                        div { class: "flex-1",
                            Input {
                                placeholder: "https://example.com",
                                value: "{url}",
                                oninput: move |event: FormEvent| {
                                    url.set(event.value());
                                },
                            }
                        }
                        Button { onclick: submit, "Scrape" }
                    }
                }
            }

            if let Some(message) = &*result.read() {
                Card {
                    CardContent {
                        p { class: "text-sm text-foreground", "{message}" }
                    }
                }
            }
        }
    }
}
