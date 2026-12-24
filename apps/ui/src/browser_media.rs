use dioxus::prelude::*;

const SHARE_SCRIPT: &str = include_str!("share.js");

pub fn save_media_file(path: &str) {
    let path = serde_json::to_string(path).unwrap_or_default();
    let script = format!(
        "const link = document.createElement('a'); link.href = {path}; \
         link.download = 'kilat-post'; link.click();"
    );
    let _ = document::eval(&script);
}

pub fn stop_sound() {
    let script = "for (const video of document.querySelectorAll('video[muted]')) \
        video.muted = true;";
    let _ = document::eval(script);
}

pub async fn send_shared_file(text: &str, path: Option<&str>) -> String {
    let values = serde_json::to_string(&(text, path)).unwrap_or_default();
    let script = format!("const [text, path] = {values}; {SHARE_SCRIPT}");
    let answer = document::eval(&script).join::<String>().await;
    answer.unwrap_or_default()
}
