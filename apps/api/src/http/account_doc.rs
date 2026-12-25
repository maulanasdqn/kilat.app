use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(paths(
    super::account_routes::create_account,
    super::account_routes::get_account,
    super::account_routes::create_session,
    super::account_routes::delete_session,
    super::account_routes::create_reset,
    super::account_routes::save_password,
    super::account_routes::update_email,
    super::account_routes::save_confirmation,
    super::account_routes::send_confirmation,
    super::email_change::send_email_change,
    super::email_change::save_new_email,
    super::leaving::get_leaving,
    super::leaving::hide_account,
    super::left_account::get_left,
    super::left_account::restore_account,
))]
pub struct AccountDoc;
