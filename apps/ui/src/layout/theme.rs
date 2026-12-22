use dioxus::prelude::*;

use crate::browser::load_theme_choice;
use crate::browser::save_theme_choice;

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
    let theme = use_context_provider(|| Theme {
        is_light: Signal::new(false),
    });
    let mut is_light = theme.is_light;
    use_effect(move || {
        spawn(async move {
            if let Some(choice) = load_theme_choice().await {
                is_light.set(choice == LIGHT_CHOICE);
            }
        });
    });
    theme
}

pub fn use_theme() -> Theme {
    use_context::<Theme>()
}
