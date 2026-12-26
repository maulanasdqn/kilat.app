use dioxus::prelude::*;

use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

const WATCH_SCRIPT: &str = include_str!("sheet_watch.js");
const BACK: &str = "fixed inset-0 m-0 flex bg-black/60";
const LOW: &str =
    "relative w-full flex-col overflow-y-auto rounded-t-2xl px-5 pb-6 pt-4 outline-none \
    sm:max-w-md sm:rounded-2xl sm:border sm:border-border";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetPlace {
    #[default]
    Bottom,
    Front,
    Side,
    Page,
    Full,
}

impl SheetPlace {
    fn build_back(self) -> String {
        let place = match self {
            Self::Bottom => "z-50 items-end justify-center sm:items-center",
            Self::Front => "z-[60] items-end justify-center sm:items-center",
            Self::Side => "z-50 justify-end",
            Self::Page => "z-50 items-center justify-center",
            Self::Full => "z-50 lg:hidden",
        };
        format!("{BACK} {place}")
    }

    fn build_sheet(self) -> String {
        match self {
            Self::Bottom => format!("{LOW} flex max-h-[85dvh] gap-3 bg-background"),
            Self::Front => format!("{LOW} flex max-h-dvh gap-5 bg-card"),
            Self::Side => "flex h-full w-full flex-col bg-background outline-none sm:max-w-md \
                sm:border-l sm:border-border"
                .to_string(),
            Self::Page => "flex h-full w-full flex-col bg-background outline-none sm:h-[80dvh] \
                sm:max-w-lg sm:rounded-2xl sm:border sm:border-border"
                .to_string(),
            Self::Full => {
                "relative flex h-full w-full flex-col gap-6 overflow-y-auto bg-background px-5 \
                py-6 outline-none"
                    .to_string()
            }
        }
    }
}

pub fn install_sheet_watch() {
    use_effect(|| {
        let _ = document::eval(WATCH_SCRIPT);
    });
}

pub fn use_step_watch(on_close: EventHandler<()>) {
    use_close_watch("step", Some(on_close));
}

fn use_close_watch(kind: &'static str, on_close: Option<EventHandler<()>>) {
    use_effect(move || {
        let can_close = on_close.is_some();
        let script = format!(
            "{WATCH_SCRIPT} window.kilatSheets.open('{kind}', {can_close}, (word) => dioxus.send(word)); \
            await new Promise(() => {{}});"
        );
        let mut events = document::eval(&script);
        spawn(async move {
            while events.recv::<String>().await.is_ok() {
                if let Some(on_close) = on_close {
                    on_close.call(());
                }
            }
        });
    });
}

#[component]
pub fn ShowSheet(
    label: String,
    #[props(default)] place: SheetPlace,
    on_close: Option<EventHandler<()>>,
    children: Element,
) -> Element {
    use_close_watch("sheet", on_close);
    let close = move |_| {
        if let Some(on_close) = on_close {
            on_close.call(());
        }
    };
    rsx! {
        div { class: "{place.build_back()}", onclick: close,
            div { class: "{place.build_sheet()}", role: "dialog", aria_label: "{label}", aria_modal: true, "data-sheet": "new",
                onclick: move |event| event.stop_propagation(),
                {children}
            }
        }
    }
}

#[component]
pub fn ShowCloseButton(on_close: EventHandler<()>) -> Element {
    rsx! {
        button { r#type: "button", class: "grid size-11 shrink-0 cursor-pointer place-items-center text-muted-foreground hover:text-foreground", aria_label: "Close", onclick: move |_| on_close.call(()), ShowIcon { name: IconName::X } }
    }
}

#[component]
pub fn ShowSheetHead(
    title: String,
    on_close: EventHandler<()>,
    #[props(default)] children: Element,
) -> Element {
    rsx! {
        div { class: "flex items-center justify-between gap-3",
            div { class: "min-w-0",
                h2 { class: "break-words text-xl font-bold text-foreground", "{title}" }
                {children}
            }
            ShowCloseButton { on_close }
        }
    }
}
