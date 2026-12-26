use dioxus::prelude::*;

const WATCH_SCRIPT: &str = "const light = window.matchMedia('(prefers-color-scheme: light)'); \
    dioxus.send(light.matches); \
    light.addEventListener('change', (event) => dioxus.send(event.matches)); \
    await new Promise(() => {});";

pub async fn load_theme_choice() -> Option<String> {
    let script = "return localStorage.getItem('kilat-theme') || '';";
    let choice = document::eval(script).join::<String>().await.ok()?;
    if choice.is_empty() {
        return None;
    }
    Some(choice)
}

pub async fn update_phone_light(mut is_phone_light: Signal<bool>) {
    let mut answers = document::eval(WATCH_SCRIPT);
    while let Ok(is_light) = answers.recv::<bool>().await {
        is_phone_light.set(is_light);
    }
}

pub fn save_theme_choice(choice: &str) {
    let script = format!(
        "localStorage.setItem('kilat-theme', '{choice}'); \
        document.cookie = 'kilat-theme={choice}; path=/; max-age=31536000; samesite=lax; secure'; \
        window.kilatBar?.('{choice}');"
    );
    let _ = document::eval(&script);
}
