use dioxus::prelude::*;

#[cfg(all(feature = "split", target_arch = "wasm32"))]
pub fn start_app(app: fn() -> Element) {
    use crate::parts::files::build_load_script;
    use crate::parts::files::LoadTurn;
    use crate::parts::loader::load_part;
    use crate::parts::Part;

    const PART_SCRIPT: &str = "document.querySelector('meta[name=\"kilat-part\"]')?.content ?? ''";

    async fn has_file(part: Part) -> bool {
        let script = build_load_script(part, LoadTurn::Wanted);
        let Ok(answer) = js_sys::eval(&format!("(async () => {{ {script} }})()")) else {
            return true;
        };
        let answer = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::from(answer)).await;
        answer.is_ok_and(|state| state.as_string().as_deref() == Some("here"))
    }

    let name = js_sys::eval(PART_SCRIPT).ok();
    let name = name.and_then(|name| name.as_string()).unwrap_or_default();
    wasm_bindgen_futures::spawn_local(async move {
        if let Some(part) = Part::find(&name) {
            if !has_file(part).await {
                let _ = js_sys::eval("window.kilatLost?.()");
                return;
            }
            load_part(part).await;
        }
        dioxus::launch(app);
    });
}

#[cfg(not(all(feature = "split", target_arch = "wasm32")))]
pub fn start_app(app: fn() -> Element) {
    dioxus::launch(app);
}
