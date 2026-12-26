use std::rc::Rc;

use dioxus::core::spawn_forever;
use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::connection::read_loss;
use crate::browser::wait_for_millis;
use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const TOAST_LIFETIME_MILLIS: u32 = 2800;
const SEND_FAILED: &str = "This did not go through";
const ACTION_LIFETIME_MILLIS: u32 = 6000;

#[derive(Clone)]
pub struct ToastAction {
    label: &'static str,
    start: Rc<dyn Fn()>,
}

#[derive(Clone)]
pub struct ToastMessage {
    id: u32,
    text: String,
    icon: IconName,
    action: Option<ToastAction>,
}

impl ToastAction {
    pub fn build(label: &'static str, start: impl Fn() + 'static) -> Self {
        Self {
            label,
            start: Rc::new(start),
        }
    }
}

impl PartialEq for ToastMessage {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Toasts {
    messages: Signal<Vec<ToastMessage>>,
    next_id: Signal<u32>,
}

impl Toasts {
    pub fn show(self, icon: IconName, text: impl Into<String>) {
        self.add(icon, text.into(), None);
    }

    pub fn show_action(self, text: impl Into<String>, action: ToastAction) {
        self.add(IconName::CircleCheck, text.into(), Some(action));
    }

    pub fn show_error(self, error: &ApiError, start: impl Fn() + 'static) {
        if error.find_loss().is_none() {
            return self.show(IconName::CircleAlert, error.to_string());
        }
        let action = ToastAction::build("Try again", start);
        self.add(IconName::CircleAlert, SEND_FAILED.to_string(), Some(action));
    }

    fn add(mut self, icon: IconName, text: String, action: Option<ToastAction>) {
        let id = *self.next_id.read();
        self.next_id.set(id + 1);
        let lifetime = if action.is_some() {
            ACTION_LIFETIME_MILLIS
        } else {
            TOAST_LIFETIME_MILLIS
        };
        let message = ToastMessage {
            id,
            text,
            icon,
            action,
        };
        self.messages.write().push(message);
        let mut messages = self.messages;
        spawn_forever(async move {
            wait_for_millis(lifetime).await;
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
    let is_video = matches!(use_route::<Route>(), Route::VideoPage { .. });
    let place = match (read_loss().is_some(), is_video) {
        (true, true) => "bottom-96 lg:bottom-28",
        (false, true) => "bottom-72 lg:bottom-5",
        (true, false) => "bottom-48 lg:bottom-28",
        (false, false) => "bottom-24 lg:bottom-5",
    };
    rsx! {
        div { class: "fixed inset-x-4 z-50 flex flex-col gap-2 sm:left-auto sm:right-5 sm:w-96 {place}", role: "status",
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
        div { class: "flex items-center gap-3 rounded-md border border-border bg-popover py-1.5 pl-4 pr-1 shadow-lg motion-page",
            ShowIcon { name: message.icon, class: "text-muted-foreground" }
            p { class: "flex-1 text-base text-foreground", "{message.text}" }
            if let Some(action) = message.action.clone() {
                button { r#type: "button", class: "h-11 shrink-0 cursor-pointer px-2 text-base font-semibold text-foreground hover:underline", onclick: move |_| { toasts.hide(id); (action.start)(); }, "{action.label}" }
            }
            button {
                r#type: "button",
                class: "grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground transition-colors hover:text-foreground",
                aria_label: "Close",
                onclick: move |_| toasts.hide(id),
                ShowIcon { name: IconName::X, class: "size-3.5" }
            }
        }
    }
}
