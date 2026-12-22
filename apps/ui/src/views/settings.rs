use dioxus::prelude::*;

use crate::layout::use_theme;
use crate::ui::button::Button;
use crate::ui::card::Card;
use crate::ui::card::CardContent;
use crate::ui::card::CardHeader;
use crate::ui::icon::Icon;
use crate::ui::icon::IconName;
use crate::ui::input::Input;
use crate::ui::page_header::PageHeader;
use crate::ui::switch::Switch;
use crate::ui::toast::use_toasts;

#[component]
pub fn Settings() -> Element {
    let toasts = use_toasts();
    rsx! {
        PageHeader { title: "Settings", description: "The API connection and the look of the dashboard.",
            Button { onclick: move |_| toasts.show(IconName::Check, "Saved the settings."),
                Icon { name: IconName::Check }
                "Save"
            }
        }
        div { class: "grid grid-cols-1 gap-4 lg:grid-cols-2",
            ConnectionCard {}
            PreferenceCard {}
        }
    }
}

#[component]
fn ConnectionCard() -> Element {
    let mut api_url = use_signal(|| "https://api.kilat.app".to_string());
    let mut is_key_shown = use_signal(|| false);
    let key_type = if is_key_shown() { "text" } else { "password" };
    let eye = if is_key_shown() {
        IconName::EyeOff
    } else {
        IconName::Eye
    };
    rsx! {
        Card {
            CardHeader { SectionTitle { icon: IconName::Server, title: "API connection" } }
            CardContent { class: "space-y-4",
                Field { label: "API base URL",
                    Input { value: "{api_url}", oninput: move |event: FormEvent| api_url.set(event.value()) }
                }
                Field { label: "API key",
                    div { class: "relative",
                        Input { input_type: key_type, placeholder: "sk_live_...", class: "pr-10" }
                        button {
                            class: "absolute right-3 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground",
                            onclick: move |_| is_key_shown.set(!is_key_shown()),
                            Icon { name: eye }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PreferenceCard() -> Element {
    let theme = use_theme();
    let mut has_alerts = use_signal(|| true);
    let mut has_video_alerts = use_signal(|| false);
    rsx! {
        Card {
            CardHeader { SectionTitle { icon: IconName::Sliders, title: "Preferences" } }
            CardContent { class: "divide-y divide-border",
                PreferenceRow { icon: IconName::Sun, title: "Light theme", detail: "Use a light background.",
                    Switch { is_on: (theme.is_light)(), on_toggle: move |is_on| theme.set_light(is_on) }
                }
                PreferenceRow { icon: IconName::Bell, title: "Job alerts", detail: "Show a notice when a job fails.",
                    Switch { is_on: has_alerts(), on_toggle: move |is_on| has_alerts.set(is_on) }
                }
                PreferenceRow { icon: IconName::Zap, title: "Video alerts", detail: "Show a notice when a video is ready.",
                    Switch { is_on: has_video_alerts(), on_toggle: move |is_on| has_video_alerts.set(is_on) }
                }
            }
        }
    }
}

#[component]
fn SectionTitle(icon: IconName, title: &'static str) -> Element {
    rsx! {
        div { class: "flex items-center gap-2",
            div { class: "text-muted-foreground", Icon { name: icon } }
            h3 { class: "font-semibold", "{title}" }
        }
    }
}

#[component]
fn Field(label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "space-y-2",
            p { class: "text-sm font-medium text-foreground", "{label}" }
            {children}
        }
    }
}

#[component]
fn PreferenceRow(
    icon: IconName,
    title: &'static str,
    detail: &'static str,
    children: Element,
) -> Element {
    rsx! {
        div { class: "flex items-center gap-3 py-3.5",
            Icon { name: icon, class: "text-muted-foreground" }
            div { class: "flex-1",
                p { class: "text-sm font-medium text-foreground", "{title}" }
                p { class: "text-xs text-muted-foreground", "{detail}" }
            }
            {children}
        }
    }
}
