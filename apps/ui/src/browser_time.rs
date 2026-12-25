use dioxus::prelude::*;
use serde::Serialize;

pub async fn wait_for_moment(timestamp: &str) {
    let quoted = serde_json::to_string(timestamp).unwrap_or_default();
    let script = format!(
        "const end = Date.parse({quoted}); const names = ['visibilitychange', 'focus', 'pageshow']; \
        await new Promise((done) => {{ const look = () => {{ if (Date.now() < end) return; \
            clearInterval(timer); names.forEach((name) => window.removeEventListener(name, look, true)); \
            done(); }}; const timer = setInterval(look, 30000); \
        names.forEach((name) => window.addEventListener(name, look, true)); look(); }}); return 0;"
    );
    let _ = document::eval(&script).join::<u32>().await;
}

pub async fn load_now_seconds() -> u32 {
    let script = "return Math.floor(Date.now() / 1000);";
    let now = document::eval(script).join::<u32>().await;
    now.unwrap_or_default()
}

pub async fn load_time_zone() -> String {
    let script = "return Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC';";
    let zone = document::eval(script).join::<String>().await;
    zone.unwrap_or_else(|_| "UTC".to_string())
}

pub async fn list_time_zones() -> Vec<String> {
    let script = "return Intl.supportedValuesOf ? Intl.supportedValuesOf('timeZone') : [];";
    let zones = document::eval(script).join::<Vec<String>>().await;
    zones.unwrap_or_default()
}

pub async fn load_local_time(timestamp: impl Serialize) -> Option<String> {
    let quoted = serde_json::to_string(&timestamp).unwrap_or_default();
    let script = format!(
        "return new Date({quoted}).toLocaleTimeString([], {{ hour: 'numeric', minute: '2-digit' }});"
    );
    document::eval(&script).join::<String>().await.ok()
}
