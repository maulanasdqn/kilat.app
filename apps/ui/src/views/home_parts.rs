use dioxus::prelude::*;

use crate::api::ad_types::Ad;
use crate::api::types::JobPage;
use crate::route::Route;
use crate::ui::card::ShowCard;
use crate::ui::card::ShowCardContent;
use crate::ui::card::ShowCardHeader;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::ad_words::find_small_image;
use crate::views::format::format_time;
use crate::views::job_row::ShowJobStatusBadge;

const MORE_LINK: &str =
    "inline-flex h-11 shrink-0 items-center gap-1 text-[0.9375rem] font-semibold text-foreground hover:underline";
const ROW: &str = "flex items-center gap-3 rounded-md p-2.5 transition-colors hover:bg-muted";

#[component]
pub fn ShowHomeSection(
    title: String,
    #[props(default)] detail: String,
    to: Route,
    link_label: String,
    children: Element,
) -> Element {
    rsx! {
        section { class: "flex flex-col gap-3",
            div { class: "flex flex-wrap items-center justify-between gap-x-3",
                div { class: "min-w-40 flex-1",
                    h2 { class: "text-xl font-bold leading-7 text-foreground", "{title}" }
                    if !detail.is_empty() {
                        p { class: "text-[0.9375rem] text-muted-foreground", "{detail}" }
                    }
                }
                Link { to, class: MORE_LINK,
                    "{link_label}"
                    ShowIcon { name: IconName::ArrowRight, class: "size-3.5" }
                }
            }
            {children}
        }
    }
}

#[component]
pub fn ShowAdLine(
    to: Route,
    ad: Option<Ad>,
    title: String,
    detail: String,
    #[props(default)] place: Option<String>,
) -> Element {
    let image = ad.as_ref().and_then(find_small_image);
    rsx! {
        Link { to, class: "group flex items-center gap-4 rounded-lg outline-none focus-visible:ring-2 focus-visible:ring-ring",
            div { class: "grid size-18 shrink-0 place-items-center overflow-hidden rounded-lg bg-muted text-muted-foreground",
                if let Some(image) = image {
                    img { class: "size-full object-cover", src: "{image}", alt: "", loading: "lazy", referrerpolicy: "no-referrer" }
                } else {
                    ShowIcon { name: IconName::Megaphone, class: "size-6" }
                }
            }
            div { class: "min-w-0",
                p { class: "line-clamp-2 break-words text-base font-semibold text-foreground group-hover:underline", "{title}" }
                p { class: "line-clamp-2 text-[0.9375rem] leading-6 text-muted-foreground", "{detail}" }
                if let Some(place) = place {
                    p { class: "text-sm leading-5 text-muted-foreground", "{place}" }
                }
            }
        }
    }
}

#[component]
fn ShowListCard(title: String, to: Route, link_label: String, children: Element) -> Element {
    rsx! {
        ShowCard {
            ShowCardHeader {
                h3 { class: "font-semibold", "{title}" }
                Link { to, class: MORE_LINK,
                    "{link_label}"
                    ShowIcon { name: IconName::ArrowRight, class: "size-3.5" }
                }
            }
            ShowCardContent { class: "motion-stagger space-y-1", {children} }
        }
    }
}

#[component]
pub fn ShowRecentJobs(page: Option<JobPage>, usage: String) -> Element {
    let jobs = page.map(|found| found.data).unwrap_or_default();
    rsx! {
        ShowListCard { title: "Recent jobs", to: Route::Jobs {}, link_label: "All jobs",
            p { class: "px-2.5 pb-1 text-xs text-muted-foreground", "Data this month: {usage}" }
            for job in jobs {
                Link { key: "{job.id}", to: Route::JobDetail { id: job.id.clone() }, class: ROW,
                    div { class: "min-w-0 flex-1",
                        p { class: "truncate text-sm text-foreground", "{job.request.url}" }
                        p { class: "text-xs text-muted-foreground", "{format_time(&job.created_at)}" }
                    }
                    ShowJobStatusBadge { status: job.status.clone() }
                }
            }
        }
    }
}
