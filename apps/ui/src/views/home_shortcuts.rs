use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::list_query::ListQuery;

struct Shortcut {
    icon: IconName,
    title: &'static str,
    detail: &'static str,
}

const SHORTCUTS: [Shortcut; 4] = [
    Shortcut {
        icon: IconName::Megaphone,
        title: "Ads",
        detail: "The ads that run the longest in your market",
    },
    Shortcut {
        icon: IconName::Store,
        title: "Shops",
        detail: "The shops behind the ads, and what they sell",
    },
    Shortcut {
        icon: IconName::ShoppingBag,
        title: "Products",
        detail: "The products that shops show the most",
    },
    Shortcut {
        icon: IconName::Bookmark,
        title: "Saved",
        detail: "Your boards with the ads you keep",
    },
];

fn find_shortcut_route(index: usize) -> Route {
    let list = ListQuery::default();
    match index {
        0 => Route::Ads { list },
        1 => Route::Shops { list },
        2 => Route::Products { list },
        _ => Route::Folders {},
    }
}

#[component]
pub fn ShowProjectsLink() -> Element {
    rsx! {
        Link { to: Route::Projects {}, class: "flex min-h-14 items-center gap-4 rounded-lg bg-muted px-4 text-base font-semibold text-foreground hover:bg-muted/80 lg:hidden",
            ShowIcon { name: IconName::Columns, class: "size-5" }
            span { class: "flex-1", "Projects" }
            ShowIcon { name: IconName::ChevronRight, class: "size-5" }
        }
    }
}

#[component]
pub fn ShowHomeShortcuts() -> Element {
    rsx! {
        nav { aria_label: "Shortcuts", class: "motion-stagger grid grid-cols-2 gap-3 lg:grid-cols-4",
            for (index, shortcut) in SHORTCUTS.iter().enumerate() {
                Link { key: "{shortcut.title}", to: find_shortcut_route(index), class: "motion-lift group flex flex-col gap-3 rounded-2xl border border-border bg-card/60 p-4 outline-none focus-visible:ring-2 focus-visible:ring-ring lg:p-5",
                    div { class: "flex items-center justify-between",
                        span { class: "flex size-10 items-center justify-center rounded-xl bg-muted text-foreground transition-colors group-hover:bg-brand group-hover:text-black",
                            ShowIcon { name: shortcut.icon, class: "size-5" }
                        }
                        ShowIcon { name: IconName::ArrowRight, class: "size-4 text-muted-foreground transition-transform group-hover:translate-x-0.5" }
                    }
                    div { class: "flex flex-col gap-1",
                        p { class: "font-semibold text-foreground", "{shortcut.title}" }
                        p { class: "text-sm leading-snug text-muted-foreground", "{shortcut.detail}" }
                    }
                }
            }
        }
    }
}
