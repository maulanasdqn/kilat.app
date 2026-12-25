use dioxus::prelude::*;

const SAVE_PAUSE_MILLIS: u32 = 300;
const SHARE_SCRIPT: &str = include_str!("share.js");

pub fn save_media_file(path: &str) {
    save_media_files(&[path.to_string()]);
}

pub fn save_media_files(paths: &[String]) {
    let paths = serde_json::to_string(paths).unwrap_or_default();
    let script = format!(
        "const paths = {paths}; for (const [place, path] of paths.entries()) {{ \
            const link = document.createElement('a'); link.href = path; \
            link.download = paths.length > 1 ? `kilat-post-${{place + 1}}` : 'kilat-post'; \
            link.click(); \
            await new Promise((done) => setTimeout(done, {SAVE_PAUSE_MILLIS})); }}"
    );
    let _ = document::eval(&script);
}

pub fn stop_sound() {
    let script = "for (const video of document.querySelectorAll('video[muted]')) \
        video.muted = true;";
    let _ = document::eval(script);
}

pub async fn send_shared_files(text: &str, paths: &[String]) -> String {
    let values = serde_json::to_string(&(text, paths)).unwrap_or_default();
    let script = format!("const [text, paths] = {values}; {SHARE_SCRIPT}");
    let answer = document::eval(&script).join::<String>().await;
    answer.unwrap_or_default()
}
