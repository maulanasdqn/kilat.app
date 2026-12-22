use dioxus::prelude::*;

pub async fn wait_for_millis(millis: u32) {
    let script = format!("await new Promise((done) => setTimeout(done, {millis})); return 0;");
    let _ = document::eval(&script).join::<u32>().await;
}

pub fn copy_to_clipboard(text: &str) {
    let quoted = serde_json::to_string(text).unwrap_or_default();
    let script = format!("navigator.clipboard.writeText({quoted});");
    let _ = document::eval(&script);
}

pub async fn load_theme_choice() -> Option<String> {
    let script = "return localStorage.getItem('kilat-theme') || '';";
    let choice = document::eval(script).join::<String>().await.ok()?;
    if choice.is_empty() {
        return None;
    }
    Some(choice)
}

pub fn save_theme_choice(choice: &str) {
    let script = format!("localStorage.setItem('kilat-theme', '{choice}');");
    let _ = document::eval(&script);
}
