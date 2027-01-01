use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use axum::http::HeaderMap;
use kilat_core::application::account_service::AccountService;
use kilat_core::domain::account::{build_email_key, Person};
use kilat_core::domain::brand_wait::BrandWaitRepository;
use kilat_core::domain::customer::CustomerRepository;
use kilat_core::domain::device::DeviceRepository;
use kilat_core::domain::error::DomainError;
use kilat_core::domain::launch::LaunchRepository;
use kilat_core::domain::mail_choice::MailChoiceRepository;
use kilat_core::domain::move_sheet::MoveSheetRepository;
use kilat_core::domain::own_brand::OwnBrandRepository;
use kilat_core::domain::removed_brand::RemovedBrandRepository;
use kilat_core::domain::yes_guest::GuestRepository;
use kilat_core::infrastructure::rate_window::RateWindow;
use uuid::Uuid;

use super::discord::DiscordSetup;
use super::phone_routes::PhoneState;

const WINDOW: Duration = Duration::from_mins(15);
const TRIES_PER_EMAIL: u32 = 10;
const TRIES_PER_CODE: u32 = 5;
const TRIES_PER_ADDRESS: u32 = 30;
const ADDRESS_HEADER: &str = "cf-connecting-ip";
const UNKNOWN_ADDRESS: &str = "unknown";
const MISSING_CATALOG: &str =
    "The shared list is not set. Set CATALOG_API_KEY and start the API again.";
const CLOSED: &str = "New accounts are not open yet. Try again later.";

pub struct AccountState {
    pub service: Arc<AccountService>,
    pub mails: Arc<dyn MailChoiceRepository>,
    pub phones: PhoneState,
    pub discord: Option<DiscordSetup>,
    pub devices: Arc<dyn DeviceRepository>,
    pub moves: Arc<dyn MoveSheetRepository>,
    pub brands: Arc<dyn OwnBrandRepository>,
    pub removals: Arc<dyn RemovedBrandRepository>,
    pub waits: Arc<dyn BrandWaitRepository>,
    pub guests: Arc<dyn GuestRepository>,
    pub launches: Arc<dyn LaunchRepository>,
    pub customers: Arc<dyn CustomerRepository>,
    pub support_email: Option<String>,
    pub catalog_id: Option<Uuid>,
    pub team_emails: HashSet<String>,
    pub is_sign_up_open: bool,
    pub is_launch_open: bool,
    pub has_mail: bool,
    pub tries: RateWindow,
}

pub fn build_tries_window() -> RateWindow {
    RateWindow::new(WINDOW)
}

pub fn read_team_emails(list: &str) -> HashSet<String> {
    list.split(',')
        .map(build_email_key)
        .filter(|email| !email.is_empty())
        .collect()
}

pub fn build_no_catalog() -> DomainError {
    DomainError::NotConfigured(MISSING_CATALOG.to_string())
}

pub fn find_address(headers: &HeaderMap) -> &str {
    headers
        .get(ADDRESS_HEADER)
        .and_then(|address| address.to_str().ok())
        .unwrap_or(UNKNOWN_ADDRESS)
}

impl AccountState {
    pub fn is_team(&self, person: &Person) -> bool {
        person.is_confirmed() && self.team_emails.contains(&person.email)
    }

    pub fn find_catalog_id(&self) -> Result<Uuid, DomainError> {
        self.catalog_id.ok_or_else(build_no_catalog)
    }

    pub fn can_invite(&self) -> bool {
        self.has_mail && self.is_sign_up_open
    }

    pub fn validate_open(&self) -> Result<(), DomainError> {
        if self.is_sign_up_open {
            return Ok(());
        }
        Err(DomainError::Forbidden(CLOSED.to_string()))
    }

    pub fn take_try(&self, headers: &HeaderMap, email: &str) -> Result<(), DomainError> {
        let email_key = format!("email:{}", build_email_key(email));
        let address_key = format!("address:{}", find_address(headers));
        let has_try = self.tries.try_take(&address_key, TRIES_PER_ADDRESS)
            && self.tries.try_take(&email_key, TRIES_PER_EMAIL);
        if has_try {
            return Ok(());
        }
        Err(DomainError::TooManyTries)
    }

    pub fn take_code_try(&self, email: &str) -> Result<(), DomainError> {
        let key = format!("code:{}", build_email_key(email));
        let has_try = self.tries.try_take(&key, TRIES_PER_CODE);
        has_try.then_some(()).ok_or(DomainError::TooManyTries)
    }

    pub fn delete_tries(&self, email: &str) {
        let email = build_email_key(email);
        self.tries.delete_usage(&format!("email:{email}"));
        self.tries.delete_usage(&format!("code:{email}"));
    }
}

#[cfg(test)]
#[path = "accounts_tests.rs"]
mod tests;
