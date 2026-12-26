use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::list_query::ListQuery;

const CLOSED_DETAIL: &str = "kilat does not write posts yet. Until then, find the ads that work in Discover and save them on a board. Your boards are ready when writing opens.";

#[component]
pub fn ShowWriterClosed(title: &'static str) -> Element {
    rsx! {
        div { class: "mx-auto flex w-full max-w-2xl flex-col gap-8",
            h1 { tabindex: "-1", class: "text-[1.75rem] font-bold leading-9 tracking-tight text-foreground outline-none", "{title}" }
            section { class: "motion-page relative isolate flex flex-col items-center gap-5 overflow-hidden rounded-3xl border border-border bg-card/60 px-6 py-14 text-center",
                div { class: "door-glow pointer-events-none absolute -top-20 left-1/2 -z-10 h-40 w-3/4 -translate-x-1/2 rounded-full bg-brand/20 blur-3xl" }
                span { class: "flex size-14 items-center justify-center rounded-2xl bg-brand/15 text-brand",
                    ShowIcon { name: IconName::Clock, class: "size-7" }
                }
                h2 { class: "text-2xl font-semibold tracking-[-0.02em] text-foreground", "Post writing opens soon" }
                p { class: "max-w-md text-base leading-relaxed text-muted-foreground", {CLOSED_DETAIL} }
                div { class: "flex flex-wrap justify-center gap-2",
                    Link { to: Route::Ads { list: ListQuery::default() }, class: "motion-press inline-flex h-11 items-center gap-2 rounded-full bg-foreground px-5 text-[0.9375rem] font-semibold text-background hover:opacity-85",
                        ShowIcon { name: IconName::Compass, class: "size-4" }
                        "Go to Discover"
                    }
                    Link { to: Route::Folders {}, class: "motion-press inline-flex h-11 items-center gap-2 rounded-full border border-border px-5 text-[0.9375rem] font-semibold text-foreground hover:bg-muted",
                        ShowIcon { name: IconName::Bookmark, class: "size-4" }
                        "See my boards"
                    }
                }
            }
        }
    }
}
