use crate::api::early::install_early_answers;
use crate::api::session::install_session;
use crate::api::session::Session;
use crate::clock::install_clock;
use crate::layout::connection_band::install_connection_watch;
use crate::layout::theme::install_theme;
use crate::layout::theme::Theme;
use crate::ui::key_watch::install_key_watch;
use crate::ui::sheet::install_sheet_watch;
use crate::ui::toast::install_toasts;
use crate::views::install_save_target;
use crate::views::install_saved_items;

pub fn install_app_state() -> (Theme, Session) {
    let theme = install_theme();
    install_toasts();
    install_sheet_watch();
    install_key_watch();
    install_saved_items();
    install_save_target();
    install_early_answers();
    install_clock();
    let session = install_session();
    install_connection_watch();
    (theme, session)
}
