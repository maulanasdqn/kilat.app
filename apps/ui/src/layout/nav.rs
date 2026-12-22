use crate::route::Route;
use crate::ui::icon::IconName;

#[derive(Clone, PartialEq)]
pub struct NavEntry {
    pub route: Route,
    pub label: &'static str,
    pub icon: IconName,
}

pub fn list_nav_entries() -> Vec<NavEntry> {
    vec![
        NavEntry {
            route: Route::Dashboard {},
            label: "Dashboard",
            icon: IconName::Dashboard,
        },
        NavEntry {
            route: Route::Playground {},
            label: "Playground",
            icon: IconName::Flask,
        },
        NavEntry {
            route: Route::Jobs {},
            label: "Jobs",
            icon: IconName::ListChecks,
        },
        NavEntry {
            route: Route::Tenants {},
            label: "Tenants",
            icon: IconName::Users,
        },
        NavEntry {
            route: Route::Carriers {},
            label: "Carriers",
            icon: IconName::Server,
        },
        NavEntry {
            route: Route::Metrics {},
            label: "Metrics",
            icon: IconName::BarChart,
        },
        NavEntry {
            route: Route::Settings {},
            label: "Settings",
            icon: IconName::Sliders,
        },
    ]
}

pub fn find_page_label(route: &Route) -> &'static str {
    match route {
        Route::JobDetail { .. } => "Job detail",
        other => list_nav_entries()
            .into_iter()
            .find(|entry| &entry.route == other)
            .map_or("kilat", |entry| entry.label),
    }
}
