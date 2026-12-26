use dioxus::prelude::*;

const LONG_PAUSE: u32 = 600_000;
const RELOAD_MILLIS: u32 = 10_000;
const PICTURE_SCRIPT: &str = include_str!("picture.js");
const TITLE_SCRIPT: &str = include_str!("title.js");
const SCROLL_SCRIPT: &str = include_str!("scroll.js");
const ASKED_SCRIPT: &str = include_str!("asked_part.js");
const START_SCRIPT: &str = include_str!("start.js");

pub async fn wait_for_millis(millis: u32) {
    let script = format!("await new Promise((done) => setTimeout(done, {millis})); return 0;");
    let _ = document::eval(&script).join::<u32>().await;
}

async fn wait_for_visit(pause: u32) {
    let script = format!(
        "await new Promise((done) => {{ let hidden = document.hidden ? Date.now() : 0; \
        const look = () => {{ \
            if (document.hidden) {{ hidden = Date.now(); return; }} \
            if (!hidden || Date.now() - hidden < {pause}) return; \
            document.removeEventListener('visibilitychange', look); done(); }}; \
        document.addEventListener('visibilitychange', look); }}); return 0;"
    );
    let _ = document::eval(&script).join::<u32>().await;
}

pub async fn wait_for_return() {
    wait_for_visit(LONG_PAUSE).await;
}

pub async fn wait_for_tab() {
    wait_for_visit(0).await;
}

pub async fn wait_for_try(millis: u32) -> bool {
    let script = format!(
        "const names = ['online', 'kilat-try']; return await new Promise((done) => {{ \
        const stop = (isEarly) => {{ clearTimeout(timer); \
            names.forEach((name) => window.removeEventListener(name, start)); done(isEarly); }}; \
        const start = () => stop(true); \
        const timer = setTimeout(() => stop(false), {millis}); \
        names.forEach((name) => window.addEventListener(name, start)); }});"
    );
    document::eval(&script)
        .join::<bool>()
        .await
        .unwrap_or_default()
}

pub fn send_early_words() {
    let _ = document::eval(START_SCRIPT);
}

pub fn start_try() {
    let _ = document::eval("window.dispatchEvent(new Event('kilat-try'));");
}

pub fn open_address(address: &str) {
    let address = serde_json::Value::from(address);
    let _ = document::eval(&format!("window.location.assign({address});"));
}

pub async fn load_page_again() {
    let _ = document::eval("window.location.reload();");
    wait_for_millis(RELOAD_MILLIS).await;
}

pub fn hide_address_values() {
    let script = "window.history.replaceState(window.history.state, '', window.location.pathname);";
    let _ = document::eval(script);
}

pub async fn is_tab_open() -> bool {
    let answer = document::eval("return !document.hidden;")
        .join::<bool>()
        .await;
    answer.unwrap_or(true)
}

pub async fn has_login_note() -> bool {
    let script = "return localStorage.getItem('kilat-login') === 'yes' \
        || document.cookie.includes('kilat-login=yes');";
    let answer = document::eval(script).join::<bool>().await;
    answer.unwrap_or_default()
}

pub fn save_login_note() {
    let script = "localStorage.setItem('kilat-login', 'yes'); \
        document.cookie = 'kilat-login=yes; path=/; max-age=31536000; samesite=lax; secure';";
    let _ = document::eval(script);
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

pub async fn load_phone_light() -> bool {
    let script = "return window.matchMedia('(prefers-color-scheme: light)').matches;";
    document::eval(script).join::<bool>().await.unwrap_or(false)
}

pub async fn load_visitor_id() -> String {
    let script = "const build = () => ([1e7]+-1e3+-4e3+-8e3+-1e11).replace(/[018]/g, (digit) => \
            (digit ^ crypto.getRandomValues(new Uint8Array(1))[0] & 15 >> digit / 4).toString(16)); \
        try { const id = localStorage.getItem('kilat-visitor') || build(); \
            localStorage.setItem('kilat-visitor', id); return id; } \
        catch { window.kilatVisitor = window.kilatVisitor || build(); return window.kilatVisitor; }";
    let id = document::eval(script).join::<String>().await;
    id.unwrap_or_default()
}

pub fn delete_old_connection() {
    let _ = document::eval("localStorage.removeItem('kilat-connection');");
}

pub fn save_theme_choice(choice: &str) {
    let script = format!(
        "localStorage.setItem('kilat-theme', '{choice}'); \
        document.cookie = 'kilat-theme={choice}; path=/; max-age=31536000; samesite=lax; secure';"
    );
    let _ = document::eval(&script);
}

pub fn scroll_main_to_top() {
    let _ =
        document::eval("for (const part of [document.querySelector('main'), window]) part?.scrollTo({ top: 0, behavior: 'smooth' });");
}

pub fn scroll_to_part(id: &str) {
    let script = format!(
        "const part = document.getElementById('{id}'); \
        part?.scrollIntoView({{ block: 'center', behavior: 'smooth' }}); \
        part?.focus({{ preventScroll: true }});"
    );
    let _ = document::eval(&script);
}

pub fn show_asked_part(id: &str) {
    let script = format!("const id = '{id}'; {ASKED_SCRIPT}");
    let _ = document::eval(&script);
}

pub fn show_part(id: &str) {
    let script = format!(
        "document.getElementById('{id}')?.scrollIntoView({{ block: 'nearest', behavior: 'smooth' }});"
    );
    let _ = document::eval(&script);
}

pub fn show_open_link(list_id: &str) {
    let script = format!(
        "const list = document.getElementById('{list_id}'); \
        const link = list?.querySelector('[aria-current=page]'); \
        if (link) {{ const place = link.getBoundingClientRect().left - list.getBoundingClientRect().left; \
        list.scrollLeft += place - (list.clientWidth - link.offsetWidth) / 2; }}"
    );
    let _ = document::eval(&script);
}

pub fn scroll_page_to_top() {
    let _ = document::eval("window.scrollTo({ top: 0, behavior: 'instant' });");
}

pub fn open_page_place() {
    let _ = document::eval(SCROLL_SCRIPT);
}

pub fn scroll_to_element(id: &str) {
    let script = format!(
        "document.getElementById('{id}')?.scrollIntoView({{ block: 'center', behavior: 'smooth' }});"
    );
    let _ = document::eval(&script);
}

pub fn move_to_field(id: &str) {
    let script = format!(
        "const field = document.getElementById('{id}'); field?.focus({{ preventScroll: true }}); \
        field?.scrollIntoView({{ block: 'center', behavior: 'smooth' }});"
    );
    let _ = document::eval(&script);
}

pub fn move_to_title() {
    let _ = document::eval(TITLE_SCRIPT);
}

pub fn move_lost_focus(id: &str) {
    let script = format!(
        "const held = document.activeElement; const field = document.getElementById('{id}'); \
        if (!held || held === document.body || held.tagName === 'H1') {{ \
        if (field && !field.disabled) {{ field.focus({{ preventScroll: true }}); return; }} \
        {TITLE_SCRIPT} }}"
    );
    let _ = document::eval(&script);
}

pub async fn save_picture_file(field_id: &str) -> Result<String, String> {
    let script = format!("const id = '{field_id}'; {PICTURE_SCRIPT}");
    let answer = document::eval(&script).join::<(String, String)>().await;
    match answer {
        Ok((key, _)) if !key.is_empty() => Ok(key),
        Ok((_, problem)) if !problem.is_empty() => Err(problem),
        _ => Err("kilat cannot read this picture. Try a different one.".to_string()),
    }
}

pub fn save_text_file(name: &str, text: &str) {
    let end = name.rsplit_once('.').map(|(_, end)| end);
    let kind = if end == Some("csv") { "csv" } else { "plain" };
    let quoted_name = serde_json::to_string(name).unwrap_or_default();
    let quoted_text = serde_json::to_string(text).unwrap_or_default();
    let script = format!(
        "const blob = new Blob([{quoted_text}], {{ type: 'text/{kind}' }}); \
         const link = document.createElement('a'); link.href = URL.createObjectURL(blob); \
         link.download = {quoted_name}; link.click(); URL.revokeObjectURL(link.href);"
    );
    let _ = document::eval(&script);
}
