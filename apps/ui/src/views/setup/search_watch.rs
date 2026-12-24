use dioxus::prelude::*;

use crate::api::brand_types::BrandSearch;
use crate::api::client::fetch_json;
use crate::browser::wait_for_millis;
use crate::ui::icon::IconName;
use crate::ui::icon::ShowIcon;
use crate::views::setup::setup_words::format_search_topic;

const POLL_MILLIS: u32 = 4_000;

#[derive(Clone, Copy, PartialEq)]
pub struct SearchWatch {
    search: Signal<Option<BrandSearch>>,
    version: Signal<u32>,
}

impl SearchWatch {
    pub fn read_version(&self) -> u32 {
        (self.version)()
    }

    pub fn find_running(&self) -> Option<BrandSearch> {
        (self.search)().filter(|search| search.is_running)
    }

    pub async fn refresh(mut self) {
        let found = fetch_json::<Option<BrandSearch>>("/brand/search").await;
        self.search.set(found.unwrap_or_default());
    }

    async fn watch(mut self) {
        self.refresh().await;
        while self
            .search
            .peek()
            .as_ref()
            .is_some_and(|row| row.is_running)
        {
            wait_for_millis(POLL_MILLIS).await;
            self.refresh().await;
            self.version += 1;
        }
    }
}

pub fn use_search_watch() -> SearchWatch {
    let watch = SearchWatch {
        search: use_signal(|| None),
        version: use_signal(|| 0),
    };
    use_hook(move || spawn(watch.watch()));
    watch
}

#[component]
pub fn ShowSearchLine(watch: SearchWatch, start: &'static str) -> Element {
    let Some(search) = watch.find_running() else {
        return rsx! {};
    };
    rsx! {
        p { class: "flex items-start gap-3 text-base leading-6 text-muted-foreground", role: "status",
            ShowIcon { name: IconName::Loader, class: "mt-1 size-4 shrink-0 animate-spin" }
            "{start} {format_search_topic(&search)}"
        }
    }
}
