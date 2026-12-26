use dioxus::prelude::*;

use crate::api::client::ApiError;
use crate::api::phone_calls::delete_phone;
use crate::api::phone_calls::load_phone;
use crate::api::phone_calls::save_phone;
use crate::api::phone_calls::PhoneView;
use crate::browser_phone::hide_phone_card;
use crate::browser_phone::load_phone_look;
use crate::browser_phone::start_phone;
use crate::browser_phone::stop_phone;
use crate::browser_phone::PhoneLook;
use crate::browser_phone::PhoneState;
use crate::route::Route;
use crate::views::account::attempt::use_attempt;
use crate::views::account::attempt::Attempt;
use crate::views::account::attempt::Problem;

const FAILED: &str = "This phone did not turn on the reminders";
const FAILED_DETAIL: &str = "Check your connection, and try again";

#[derive(Clone, Copy, PartialEq)]
pub struct PhoneChoice {
    look: Signal<Option<PhoneLook>>,
    public_key: Signal<String>,
    pub attempt: Attempt,
}

pub fn merge_phone(look: PhoneLook, view: &PhoneView) -> PhoneLook {
    let is_saved = look.address.is_some() && look.address == view.address;
    let state = match look.state {
        _ if !view.is_open => PhoneState::Closed,
        PhoneState::Ask if is_saved => PhoneState::On,
        state => state,
    };
    PhoneLook { state, ..look }
}

impl PhoneLook {
    pub fn can_offer(&self) -> bool {
        !self.is_hidden && matches!(self.state, PhoneState::Ask | PhoneState::Install)
    }

    pub fn is_first_start(&self) -> bool {
        self.is_home && !self.is_hidden && self.state == PhoneState::Ask
    }
}

impl PhoneChoice {
    pub fn read_look(&self) -> Option<PhoneLook> {
        (self.look)()
    }

    fn set_state(mut self, state: PhoneState) {
        if let Some(look) = self.look.write().as_mut() {
            look.state = state;
        }
    }

    async fn load(mut self) -> Result<(), ApiError> {
        let mut look = load_phone_look().await;
        if look.state != PhoneState::Closed {
            let view = load_phone().await?;
            look = merge_phone(look, &view);
            self.public_key.set(view.public_key);
        }
        self.look.set(Some(look));
        Ok(())
    }

    pub fn start(self) {
        if self.attempt.is_running() {
            return;
        }
        let started = start_phone(&self.public_key.peek());
        self.attempt.start(async move {
            let failed = || Problem::build(FAILED, FAILED_DETAIL);
            let started = started.await.ok_or_else(failed)?;
            let state = match started.phone {
                Some(phone) => {
                    save_phone(&phone).await?;
                    PhoneState::On
                }
                None => started.state,
            };
            self.set_state(state);
            Ok(())
        });
    }

    pub fn stop(self) {
        self.attempt.start(async move {
            delete_phone().await?;
            stop_phone().await;
            self.set_state(PhoneState::Ask);
            Ok(())
        });
    }

    pub fn hide(mut self) {
        hide_phone_card();
        if let Some(look) = self.look.write().as_mut() {
            look.is_hidden = true;
        }
    }
}

pub fn use_phone() -> PhoneChoice {
    let choice = PhoneChoice {
        look: use_signal(|| None),
        public_key: use_signal(String::new),
        attempt: use_attempt(),
    };
    use_hook(move || {
        spawn(async move {
            if choice.load().await.is_err() {
                let mut look = choice.look;
                look.set(Some(PhoneLook::default()));
            }
        })
    });
    choice
}

pub fn use_first_phone(can_write: bool) {
    let pages = use_navigator();
    use_effect(use_reactive!(|can_write| {
        if !can_write {
            return;
        }
        spawn(async move {
            let look = load_phone_look().await;
            if !look.is_first_start() {
                return;
            }
            let view = load_phone().await;
            if view.is_ok_and(|view| merge_phone(look, &view).is_first_start()) {
                let post = String::new();
                pages.push(Route::Reminders { post });
            }
        });
    }));
}

#[cfg(test)]
#[path = "choice_tests.rs"]
mod tests;
