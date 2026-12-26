use dioxus::prelude::*;

const LINK: &str = "inline-flex min-h-11 shrink-0 cursor-pointer items-center text-base \
    font-semibold text-foreground underline underline-offset-4";

#[component]
pub fn ShowRow(
    #[props(into)] title: String,
    #[props(into)] detail: String,
    #[props(default)] label: Option<&'static str>,
    on_open: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "flex min-h-[4.75rem] items-center justify-between gap-4 py-3",
            div { class: "flex min-w-0 flex-col",
                h2 { class: "break-words text-base font-semibold leading-6 text-foreground", "{title}" }
                if !detail.is_empty() {
                    p { class: "break-words text-[0.9375rem] leading-[1.375rem] text-muted-foreground", "{detail}" }
                }
            }
            if let Some(label) = label {
                button { r#type: "button", class: LINK, aria_label: "{label}: {title}", onclick: move |_| on_open.call(()), "{label}" }
            }
        }
    }
}
