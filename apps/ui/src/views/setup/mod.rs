mod brand_facts;
mod check;
pub mod check_fields;
mod check_lines;
pub mod draft_save;
mod first_post;
mod ideas;
pub mod product_types;
mod rival_rows;
mod rivals;
mod search_watch;
pub mod search_words;
mod second_brand;
pub mod setup_words;
mod site_watch;
mod start;
mod state;

use dioxus::prelude::*;

pub use setup_words::format_reason;
pub use state::is_setup_open;
pub use state::save_wanted_start;
pub use state::ShowSetupCard;
pub use state::ShowSetupStart;

use crate::api::brand_types::SetupStep;
use crate::api::session::use_session;
use crate::api::session::Visit;
use crate::browser::move_to_title;
use crate::browser::scroll_page_to_top;
use crate::views::account::confirm_later::ShowConfirmLater;
use crate::views::install_market;
use crate::views::load_state::ShowErrorCard;
use crate::views::load_state::ShowSplashScreen;
use crate::views::setup::check::ShowCheckPage;
use crate::views::setup::first_post::ShowFirstPost;
use crate::views::setup::ideas::ShowIdeasPage;
use crate::views::setup::rivals::ShowRivalsPage;
use crate::views::setup::start::ShowStartPage;
use crate::views::setup::state::install_setup;
use crate::views::ShowDoor;
use crate::views::ShowSaveSheet;

#[component]
pub fn ShowWelcome() -> Element {
    match (use_session().visit)() {
        Visit::Loading => rsx! { ShowSplashScreen {} },
        Visit::Visitor => rsx! { ShowDoor {} },
        Visit::Failed(error) => {
            rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } }
        }
        Visit::Person(_) => rsx! { ShowSetupPages {} },
    }
}

fn use_step_top(step: Signal<SetupStep>) {
    let mut shown = use_signal(|| None);
    use_effect(move || {
        let now = step();
        let before = *shown.peek();
        shown.set(Some(now));
        if before.is_some_and(|before| before != now) {
            scroll_page_to_top();
            move_to_title();
        }
    });
}

#[component]
fn ShowSetupPages() -> Element {
    install_market();
    let setup = install_setup();
    use_step_top(setup.step);
    let has_first_post = (setup.is_first)() && use_session().can_write();
    if let Some(error) = (setup.error)() {
        return rsx! { div { class: "mx-auto max-w-xl p-6", ShowErrorCard { error } } };
    }
    let Some(brand) = (setup.brand)() else {
        return rsx! { ShowSplashScreen {} };
    };
    let page = match (setup.step)() {
        SetupStep::Start => rsx! { ShowStartPage {} },
        SetupStep::Check => rsx! { ShowCheckPage { brand } },
        SetupStep::Rivals => rsx! { ShowRivalsPage { brand } },
        SetupStep::Done if has_first_post => rsx! { ShowFirstPost {} },
        SetupStep::Done => rsx! { ShowIdeasPage { brand, ShowConfirmLater {} } },
    };
    rsx! {
        {page}
        ShowSaveSheet {}
    }
}
