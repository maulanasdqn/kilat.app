use dioxus::prelude::*;

use crate::api::page_cookies::find_page_cookie;
use crate::layout::theme_store::load_theme_choice;
use crate::layout::theme_store::save_theme_choice;
use crate::layout::theme_store::update_phone_light;

const THEME_COOKIE: &str = "kilat-theme";
const LIGHT_CHOICE: &str = "light";
const DARK_CHOICE: &str = "dark";

#[derive(Clone, Copy)]
pub struct Theme {
    choice: Signal<Option<bool>>,
    is_phone_light: Signal<bool>,
}

fn read_choice(text: &str) -> Option<bool> {
    match text {
        LIGHT_CHOICE => Some(true),
        DARK_CHOICE => Some(false),
        _ => None,
    }
}

const fn get_class(choice: Option<bool>) -> &'static str {
    match choice {
        Some(true) => LIGHT_CHOICE,
        Some(false) => DARK_CHOICE,
        None => "",
    }
}

impl Theme {
    pub fn is_light(self) -> bool {
        (self.choice)().unwrap_or_else(|| (self.is_phone_light)())
    }

    pub fn find_class(self) -> &'static str {
        get_class((self.choice)())
    }

    pub fn set_light(mut self, is_light: bool) {
        self.choice.set(Some(is_light));
        save_theme_choice(get_class(Some(is_light)));
    }
}

pub fn install_theme() -> Theme {
    let choice = use_server_cached(|| {
        let cookie = find_page_cookie(THEME_COOKIE);
        cookie.and_then(|text| read_choice(&text))
    });
    let theme = use_context_provider(|| Theme {
        choice: Signal::new(choice),
        is_phone_light: Signal::new(false),
    });
    use_effect(move || {
        spawn(update_phone_light(theme.is_phone_light));
        spawn(async move {
            let stored = load_theme_choice().await;
            if let Some(is_light) = stored.as_deref().and_then(read_choice) {
                theme.set_light(is_light);
            }
        });
    });
    theme
}

pub fn use_theme() -> Theme {
    use_context::<Theme>()
}

#[cfg(test)]
#[path = "theme_tests.rs"]
mod tests;
