use dioxus::prelude::*;

#[component]
pub fn ShowChoiceRow(
    group: &'static str,
    label: String,
    #[props(default)] price: String,
    is_chosen: bool,
    #[props(default)] is_card: bool,
    on_choice: EventHandler<()>,
    children: Element,
) -> Element {
    let (look, mark) = if is_chosen {
        ("border-primary bg-muted", "border-primary")
    } else {
        ("border-foreground/40", "border-foreground/60")
    };
    let (hidden, line) = if is_card {
        ("lg:hidden", "lg:flex-col lg:gap-y-1")
    } else {
        ("", "")
    };
    rsx! {
        label { class: "relative flex cursor-pointer items-start gap-4 rounded-lg border-2 p-4 lg:p-6 focus-within:ring-2 focus-within:ring-ring {look}",
            input { class: "sr-only", r#type: "radio", name: group, checked: is_chosen, onchange: move |_| on_choice.call(()) }
            span { class: "mt-1 grid size-5 shrink-0 place-items-center rounded-full border-2 {mark} {hidden}", aria_hidden: true,
                if is_chosen {
                    span { class: "size-2.5 rounded-full bg-primary" }
                }
            }
            span { class: "flex min-w-0 flex-1 flex-col gap-1",
                span { class: "flex flex-wrap items-baseline justify-between gap-x-3 {line}",
                    span { class: "min-w-0 text-lg font-bold leading-7 text-foreground [overflow-wrap:anywhere]", "{label}" }
                    if !price.is_empty() {
                        span { class: "text-lg font-semibold leading-7 text-foreground", "{price}" }
                    }
                }
                {children}
            }
        }
    }
}
