use dioxus::prelude::*;

const SHARE_SCRIPT: &str = include_str!("share.js");

pub fn save_image_file(key: &str) {
    save_media_file(&format!("/api/v1/media/{key}"));
}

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

pub async fn send_shared_post(text: &str, key: Option<&str>) -> String {
    let path = key.map(|key| format!("/api/v1/media/{key}"));
    send_shared_text((text, path.as_deref())).await
}

pub async fn send_shared_file(text: &str, path: &str) -> String {
    send_shared_text((text, Some(path))).await
}

async fn send_shared_text(values: (&str, Option<&str>)) -> String {
    let values = serde_json::to_string(&values).unwrap_or_default();
    let script = format!("const [text, path] = {values}; {SHARE_SCRIPT}");
    let answer = document::eval(&script).join::<String>().await;
    answer.unwrap_or_default()
}
