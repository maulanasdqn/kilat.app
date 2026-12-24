use dioxus::prelude::*;

use crate::api::page_cookies::has_page_cookie;
use crate::browser::load_theme_choice;
use crate::browser::save_theme_choice;

const THEME_COOKIE: &str = "kilat-theme";
const LIGHT_CHOICE: &str = "light";
const DARK_CHOICE: &str = "dark";

#[derive(Clone, Copy)]
pub struct Theme {
    pub is_light: Signal<bool>,
}

impl Theme {
    pub fn set_light(mut self, is_light: bool) {
        self.is_light.set(is_light);
        let choice = if is_light { LIGHT_CHOICE } else { DARK_CHOICE };
        save_theme_choice(choice);
    }
}

pub fn install_theme() -> Theme {
    let is_light = use_server_cached(|| has_page_cookie(THEME_COOKIE, LIGHT_CHOICE));
    let theme = use_context_provider(|| Theme {
        is_light: Signal::new(is_light),
    });
    let mut is_light = theme.is_light;
    use_effect(move || {
        spawn(async move {
            if let Some(choice) = load_theme_choice().await {
                is_light.set(choice == LIGHT_CHOICE);
                save_theme_choice(&choice);
            }
        });
    });
    theme
}

pub fn use_theme() -> Theme {
    use_context::<Theme>()
}
