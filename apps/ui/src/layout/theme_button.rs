use dioxus::prelude::*;

use crate::layout::theme::use_theme;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;

#[component]
pub fn ShowThemeButton() -> Element {
    let theme = use_theme();
    let is_light = (theme.is_light)();
    let (icon, label) = if is_light {
        (IconName::Moon, "Use dark colors")
    } else {
        (IconName::Sun, "Use light colors")
    };
    rsx! {
        button {
            r#type: "button",
            title: label,
            aria_label: label,
            class: "flex size-9 cursor-pointer items-center justify-center rounded-full text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring",
            onclick: move |_| theme.set_light(!is_light),
            ShowIcon { name: icon }
        }
    }
}
