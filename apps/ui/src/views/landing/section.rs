use dioxus::prelude::*;

#[component]
pub fn ShowSection(
    title: String,
    #[props(default)] detail: String,
    #[props(default)] id: Option<&'static str>,
    children: Element,
) -> Element {
    rsx! {
        section { id, class: "grid scroll-mt-8 gap-5 lg:grid-cols-[1fr_2fr] lg:gap-10",
            div { class: "flex flex-col gap-2",
                h2 { class: "text-balance text-[1.75rem] font-bold leading-[2.125rem] tracking-[-0.02em] text-foreground lg:text-4xl lg:leading-[2.75rem]", "{title}" }
                if !detail.is_empty() {
                    p { class: "text-[1.0625rem] leading-[1.625rem] text-foreground/80 lg:text-lg", "{detail}" }
                }
            }
            {children}
        }
    }
}
