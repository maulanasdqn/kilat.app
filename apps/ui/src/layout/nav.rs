use crate::route::Route;
use crate::ui::icon::IconName;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NavSection {
    Main,
    Tools,
}

#[derive(Clone, PartialEq)]
pub struct NavEntry {
    pub route: Route,
    pub label: &'static str,
    pub icon: IconName,
    pub section: NavSection,
}

type NavItem = (Route, &'static str, IconName);

fn build_section(section: NavSection, items: Vec<NavItem>) -> Vec<NavEntry> {
    items
        .into_iter()
        .map(|(route, label, icon)| NavEntry {
            route,
            label,
            icon,
            section,
        })
        .collect()
}

pub fn list_nav_entries() -> Vec<NavEntry> {
    let main = vec![
        (Route::Dashboard {}, "Home", IconName::Dashboard),
        (Route::Shops {}, "Explorer", IconName::Compass),
        (Route::Brandtracker {}, "Brandtracker", IconName::Bookmark),
        (Route::Folders {}, "Folders", IconName::Folder),
        (Route::Collect {}, "Collect", IconName::Play),
    ];
    let tools = vec![
        (Route::Jobs {}, "Jobs", IconName::ListChecks),
        (Route::Playground {}, "Playground", IconName::Flask),
        (Route::Metrics {}, "Metrics", IconName::BarChart),
        (Route::Settings {}, "Settings", IconName::Sliders),
    ];
    let mut entries = build_section(NavSection::Main, main);
    entries.extend(build_section(NavSection::Tools, tools));
    entries
}

pub fn is_explorer_route(route: &Route) -> bool {
    matches!(
        route,
        Route::Shops {}
            | Route::ShopDetail { .. }
            | Route::Products {}
            | Route::Ads {}
            | Route::Advertisers {}
    )
}

pub fn is_entry_active(entry: &NavEntry, route: &Route) -> bool {
    match (&entry.route, route) {
        (Route::Shops {}, current) => is_explorer_route(current),
        (Route::Jobs {}, Route::JobDetail { .. }) => true,
        (wanted, current) => wanted == current,
    }
}

pub fn find_page_label(route: &Route) -> &'static str {
    match route {
        Route::JobDetail { .. } => "Job detail",
        Route::ShopDetail { .. } => "Shop detail",
        Route::Shops {} => "Shops",
        Route::Products {} => "Products",
        Route::Ads {} => "Ads",
        Route::Advertisers {} => "Advertisers",
        other => list_nav_entries()
            .into_iter()
            .find(|entry| &entry.route == other)
            .map_or("kilat", |entry| entry.label),
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
