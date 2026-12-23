use crate::route::Route;
use crate::ui::icon::IconName;

#[derive(Clone, PartialEq)]
pub struct NavEntry {
    pub route: Route,
    pub label: &'static str,
    pub icon: IconName,
}

fn build_entry(route: Route, label: &'static str, icon: IconName) -> NavEntry {
    NavEntry { route, label, icon }
}

pub fn list_nav_entries() -> Vec<NavEntry> {
    vec![
        build_entry(Route::Dashboard {}, "Overview", IconName::Dashboard),
        build_entry(Route::Collect {}, "Collect", IconName::Play),
        build_entry(Route::Shops {}, "Shops", IconName::Store),
        build_entry(Route::Products {}, "Products", IconName::ShoppingBag),
        build_entry(Route::Ads {}, "Ads", IconName::Megaphone),
        build_entry(Route::Advertisers {}, "Advertisers", IconName::Briefcase),
        build_entry(Route::Jobs {}, "Jobs", IconName::ListChecks),
        build_entry(Route::Playground {}, "Playground", IconName::Flask),
        build_entry(Route::Tenants {}, "Tenants", IconName::Users),
        build_entry(Route::Metrics {}, "Metrics", IconName::BarChart),
        build_entry(Route::Settings {}, "Settings", IconName::Sliders),
    ]
}

pub fn find_page_label(route: &Route) -> &'static str {
    match route {
        Route::JobDetail { .. } => "Job detail",
        Route::ShopDetail { .. } => "Shop detail",
        other => list_nav_entries()
            .into_iter()
            .find(|entry| &entry.route == other)
            .map_or("kilat", |entry| entry.label),
    }
}
