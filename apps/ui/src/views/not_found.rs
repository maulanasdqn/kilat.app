use dioxus::prelude::*;

use crate::route::Route;
use crate::views::list_query::ListQuery;

#[component]
pub fn ShowMissingPage(segments: Vec<String>) -> Element {
    let address = segments.join("/");
    rsx! {
        div { class: "mx-auto flex min-h-[70dvh] max-w-md flex-col justify-center gap-4 p-6",
            h1 { class: "text-2xl font-bold tracking-tight text-foreground", "This page does not exist" }
            p { class: "break-words text-muted-foreground", "Nothing is at /{address}. The link can be old, or a letter is wrong." }
            Link { to: Route::Ads { list: ListQuery::default() }, class: "flex h-12 items-center justify-center rounded-lg bg-primary text-base font-semibold text-primary-foreground hover:bg-primary/85", "See the ads" }
        }
    }
}
