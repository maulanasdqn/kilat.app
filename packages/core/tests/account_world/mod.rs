use std::sync::Arc;

use kilat_core::adapter::memory::{MemoryAccountRepository, MemoryMailer};
use kilat_core::application::account_service::{AccountPorts, AccountService};
use kilat_core::domain::account::Credentials;

pub const EMAIL: &str = "sam@example.com";
pub const PASSWORD: &str = "coffee beans";

pub struct World {
    pub service: AccountService,
    pub mailer: Arc<MemoryMailer>,
}

pub fn build_world() -> World {
    let mailer = Arc::new(MemoryMailer::default());
    let ports = AccountPorts {
        accounts: Arc::new(MemoryAccountRepository::default()),
        mailer: mailer.clone(),
        site_url: "https://kilat.test/".to_string(),
    };
    let service = AccountService::build(ports).expect("The service did not build.");
    World { service, mailer }
}

pub fn build_credentials(password: &str) -> Credentials {
    Credentials {
        email: EMAIL.to_string(),
        password: password.to_string(),
    }
}
