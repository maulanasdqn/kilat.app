mod check;
mod check_fields;
mod draft_save;
mod ideas;
mod product_types;
mod rivals;
mod setup_words;
mod start;
mod state;

use dioxus::prelude::*;

pub use state::is_setup_open;
pub use state::SetupCard;

use crate::api::brand_types::SetupStep;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::views::account::confirm_later::ConfirmLater;
use crate::views::install_market;
use crate::views::load_state::ErrorCard;
use crate::views::load_state::SplashScreen;
use crate::views::setup::check::CheckPage;
use crate::views::setup::ideas::IdeasPage;
use crate::views::setup::rivals::RivalsPage;
use crate::views::setup::start::StartPage;
use crate::views::setup::state::install_setup;
use crate::views::SignUp;

#[component]
pub fn Welcome() -> Element {
    match (use_session().visit)() {
        Visit::Loading => rsx! { SplashScreen {} },
        Visit::Visitor => rsx! { SignUp {} },
        Visit::Failed(error) => rsx! { div { class: "mx-auto max-w-xl p-6", ErrorCard { error } } },
        Visit::Person(_) => rsx! { SetupPages {} },
    }
}

#[component]
fn SetupPages() -> Element {
    install_market();
    let setup = install_setup();
    if let Some(error) = (setup.error)() {
        return rsx! { div { class: "mx-auto max-w-xl p-6", ErrorCard { error } } };
    }
    let Some(brand) = (setup.brand)() else {
        return rsx! { SplashScreen {} };
    };
    match (setup.step)() {
        SetupStep::Start => rsx! { StartPage {} },
        SetupStep::Check => rsx! { CheckPage { brand } },
        SetupStep::Rivals => rsx! { RivalsPage { brand } },
        SetupStep::Done => rsx! { IdeasPage { brand, ConfirmLater {} } },
    }
}
