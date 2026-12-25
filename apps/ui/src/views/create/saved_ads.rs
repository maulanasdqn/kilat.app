use dioxus::prelude::*;

use crate::route::Route;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::format::format_noun_count;
use crate::views::list_query::ListQuery;
use crate::views::saved_items::use_saved_items;

#[component]
pub fn ShowSavedAdsLink() -> Element {
    let count = use_saved_items().count_kind("ad");
    let (to, label) = match count {
        0 => (
            Route::Ads {
                list: ListQuery::default(),
            },
            "Start from an ad".to_string(),
        ),
        1 => (Route::Folders {}, "Start from your saved ad".to_string()),
        count => (
            Route::Folders {},
            format!(
                "Start from one of your {}",
                format_noun_count(count, "saved ad")
            ),
        ),
    };
    rsx! {
        Link { to, class: "flex items-center gap-4 rounded-lg bg-muted p-4 text-base font-semibold text-foreground hover:bg-muted/70",
            span { class: "flex-1", "{label}" }
            ShowIcon { name: IconName::ChevronRight, class: "size-5 text-muted-foreground" }
        }
    }
}
