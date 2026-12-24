use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const TOAST_LIFETIME_MILLIS: u32 = 2800;

#[derive(Clone, PartialEq)]
pub struct ToastMessage {
    id: u32,
    text: String,
    icon: IconName,
}

#[derive(Clone, Copy)]
pub struct Toasts {
    messages: Signal<Vec<ToastMessage>>,
    next_id: Signal<u32>,
}

impl Toasts {
    pub fn show(mut self, icon: IconName, text: impl Into<String>) {
        let id = *self.next_id.read();
        self.next_id.set(id + 1);
        let text = text.into();
        self.messages.write().push(ToastMessage { id, text, icon });
        let mut messages = self.messages;
        spawn_forever(async move {
            wait_for_millis(TOAST_LIFETIME_MILLIS).await;
            messages.write().retain(|message| message.id != id);
        });
    }

    pub fn hide(mut self, id: u32) {
        self.messages.write().retain(|message| message.id != id);
    }
}

pub fn install_toasts() -> Toasts {
    use_context_provider(|| Toasts {
        messages: Signal::new(Vec::new()),
        next_id: Signal::new(0),
    })
}

pub fn use_toasts() -> Toasts {
    use_context::<Toasts>()
}

#[component]
pub fn ShowToastStack() -> Element {
    let toasts = use_toasts();
    let messages = toasts.messages.read().clone();
    rsx! {
        div { class: "fixed bottom-24 right-5 z-50 flex w-80 flex-col gap-2 lg:bottom-5", role: "status",
            for message in messages {
                ShowToastCard { key: "{message.id}", message }
            }
        }
    }
}

#[component]
fn ShowToastCard(message: ToastMessage) -> Element {
    let toasts = use_toasts();
    let id = message.id;
    rsx! {
        div { class: "flex items-center gap-3 rounded-md border border-border bg-popover px-4 py-3 shadow-lg motion-page",
            ShowIcon { name: message.icon, class: "text-muted-foreground" }
            p { class: "flex-1 text-sm text-foreground", "{message.text}" }
            button {
                class: "text-muted-foreground hover:text-foreground transition-colors",
                aria_label: "Close",
                onclick: move |_| toasts.hide(id),
                ShowIcon { name: IconName::X, class: "size-3.5" }
            }
        }
    }
}
