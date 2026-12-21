use dioxus::prelude::*;

use crate::ui::button::Button;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::input::Input;

#[component]
pub fn Settings() -> Element {
    let mut api_url = use_signal(|| "http://localhost:3002".to_string());
    let mut saved = use_signal(|| false);

    let save = move |_| {
        saved.set(true);
    };

    rsx! {
        div { class: "space-y-6",
            h2 { class: "text-2xl font-bold text-foreground", "Settings" }

            Card {
                CardHeader {
                    h3 { class: "text-lg font-semibold", "API Configuration" }
                }
                CardContent {
                    div { class: "space-y-4",
                        div {
                            label { class: "text-sm font-medium text-foreground block mb-2",
                                "API Base URL"
                            }
                            Input {
                                value: "{api_url}",
                                placeholder: "http://localhost:3002",
                                oninput: move |event: FormEvent| {
                                    api_url.set(event.value());
                                    saved.set(false);
                                },
                            }
                        }
                        div { class: "flex items-center gap-3",
                            Button { onclick: save, "Save" }
                            if *saved.read() {
                                p { class: "text-sm text-success", "Saved." }
                            }
                        }
                    }
                }
            }
        }
    }
}
