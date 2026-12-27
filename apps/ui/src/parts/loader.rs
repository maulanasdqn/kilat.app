use dioxus::prelude::*;

use crate::browser::wait_for_millis;
use crate::parts::files::load_file;
use crate::parts::files::FileState;
use crate::parts::files::LoadTurn;
use crate::parts::Part;

const QUIET_MILLIS: u32 = 3_000;

#[cfg(all(feature = "split", target_arch = "wasm32"))]
mod split {
    use dioxus::prelude::*;
    use wasm_split::lazy_loader;
    use wasm_split::LazyLoader;

    use crate::parts::discover::show_discover;
    use crate::parts::home::show_home;
    use crate::parts::posts::show_posts;
    use crate::parts::projects::show_projects;
    use crate::parts::publish::show_publish;
    use crate::parts::settings::show_settings;
    use crate::parts::staff::show_staff;
    use crate::parts::yes::show_yes;
    use crate::parts::Part;
    use crate::route::Route;

    type PartLoader = LazyLoader<Route, Element>;

    static HOME: PartLoader = lazy_loader!(extern "home" fn show_home(route: Route) -> Element);
    static DISCOVER: PartLoader =
        lazy_loader!(extern "discover" fn show_discover(route: Route) -> Element);
    static POSTS: PartLoader = lazy_loader!(extern "posts" fn show_posts(route: Route) -> Element);
    static PROJECTS: PartLoader =
        lazy_loader!(extern "projects" fn show_projects(route: Route) -> Element);
    static PUBLISH: PartLoader =
        lazy_loader!(extern "publish" fn show_publish(route: Route) -> Element);
    static YES: PartLoader = lazy_loader!(extern "yes" fn show_yes(route: Route) -> Element);
    static SETTINGS: PartLoader =
        lazy_loader!(extern "settings" fn show_settings(route: Route) -> Element);
    static STAFF: PartLoader = lazy_loader!(extern "staff" fn show_staff(route: Route) -> Element);

    fn get_loader(part: Part) -> &'static PartLoader {
        match part {
            Part::Home => &HOME,
            Part::Discover => &DISCOVER,
            Part::Posts => &POSTS,
            Part::Projects => &PROJECTS,
            Part::Publish => &PUBLISH,
            Part::Yes => &YES,
            Part::Settings => &SETTINGS,
            Part::Staff => &STAFF,
        }
    }

    pub async fn load_part(part: Part) {
        get_loader(part).load().await;
    }

    pub fn show_page((part, route): (Part, Route), show_wait: impl FnOnce() -> Element) -> Element {
        let page = get_loader(part).call(route);
        page.unwrap_or_else(|_| show_wait())
    }
}

#[cfg(not(all(feature = "split", target_arch = "wasm32")))]
mod split {
    use dioxus::prelude::*;

    use crate::parts::discover::show_discover;
    use crate::parts::home::show_home;
    use crate::parts::posts::show_posts;
    use crate::parts::projects::show_projects;
    use crate::parts::publish::show_publish;
    use crate::parts::settings::show_settings;
    use crate::parts::staff::show_staff;
    use crate::parts::yes::show_yes;
    use crate::parts::Part;
    use crate::route::Route;

    pub async fn load_part(_part: Part) {}

    pub fn show_page((part, route): (Part, Route), _: impl FnOnce() -> Element) -> Element {
        match part {
            Part::Home => show_home(route),
            Part::Discover => show_discover(route),
            Part::Posts => show_posts(route),
            Part::Projects => show_projects(route),
            Part::Publish => show_publish(route),
            Part::Yes => show_yes(route),
            Part::Settings => show_settings(route),
            Part::Staff => show_staff(route),
        }
    }
}

pub use split::load_part;
pub use split::show_page;

async fn wait_for_quiet() -> bool {
    wait_for_millis(QUIET_MILLIS).await;
    let answer = document::eval("return !navigator.connection?.saveData;");
    answer.join::<bool>().await.unwrap_or_default()
}

async fn load_early(part: Part) {
    if load_file(part, LoadTurn::Early).await == FileState::Here {
        load_part(part).await;
    }
}

pub fn use_home_part(is_wanted: bool) {
    use_future(move || async move {
        if is_wanted && wait_for_quiet().await {
            load_early(Part::Home).await;
        }
    });
}

pub async fn load_later_parts() {
    if !wait_for_quiet().await {
        return;
    }
    let parts = Part::ALL.into_iter();
    for part in parts.filter(|part| !matches!(part, Part::Yes | Part::Staff)) {
        load_early(part).await;
    }
}
