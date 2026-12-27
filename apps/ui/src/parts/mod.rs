pub mod discover;
mod files;
pub mod home;
mod loader;
mod page;
pub mod posts;
pub mod projects;
pub mod publish;
pub mod settings;
pub mod staff;
#[cfg(not(feature = "server"))]
mod start;
pub mod yes;

pub use files::send_part_facts;
pub use files::ShowPartFiles;
pub use loader::load_later_parts;
pub use loader::use_home_part;
pub use page::ShowPart;
#[cfg(not(feature = "server"))]
pub use start::start_app;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Home,
    Discover,
    Posts,
    Projects,
    Publish,
    Yes,
    Settings,
    Staff,
}

impl Part {
    pub const ALL: [Self; 8] = [
        Self::Home,
        Self::Discover,
        Self::Posts,
        Self::Projects,
        Self::Publish,
        Self::Yes,
        Self::Settings,
        Self::Staff,
    ];

    pub fn get_name(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Discover => "discover",
            Self::Posts => "posts",
            Self::Projects => "projects",
            Self::Publish => "publish",
            Self::Yes => "yes",
            Self::Settings => "settings",
            Self::Staff => "staff",
        }
    }

    #[cfg(any(test, all(feature = "split", target_arch = "wasm32")))]
    pub fn find(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|part| part.get_name() == name)
    }
}

macro_rules! build_part {
    ($show:ident, $part:expr; $($page:ident { $($field:ident: $kind:ty),* } => $view:ident;)*) => {
        pub fn $show(route: Route) -> Element {
            match route {
                $(Route::$page { $($field),* } => rsx! { $view { $($field: $field),* } },)*
                _ => rsx! {},
            }
        }

        $(
            #[component]
            pub fn $page($($field: $kind),*) -> Element {
                rsx! { ShowPart { part: $part, route: Route::$page { $($field),* } } }
            }
        )*
    };
}
pub(crate) use build_part;

#[cfg(test)]
#[path = "part_tests.rs"]
mod tests;
