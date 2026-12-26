use dioxus::prelude::*;

#[cfg(all(feature = "split", target_arch = "wasm32"))]
pub fn start_app(app: fn() -> Element) {
    use crate::parts::loader::load_part;
    use crate::parts::Part;

    const PART_SCRIPT: &str = "document.querySelector('meta[name=\"kilat-part\"]')?.content ?? ''";

    let name = js_sys::eval(PART_SCRIPT).ok();
    let name = name.and_then(|name| name.as_string()).unwrap_or_default();
    wasm_bindgen_futures::spawn_local(async move {
        if let Some(part) = Part::find(&name) {
            load_part(part).await;
        }
        dioxus::launch(app);
    });
}

#[cfg(not(all(feature = "split", target_arch = "wasm32")))]
pub fn start_app(app: fn() -> Element) {
    dioxus::launch(app);
}
