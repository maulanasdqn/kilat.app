use serde::Deserialize;
use serde::Serialize;

use crate::api::brand_types::SiteRequest;
use crate::api::brand_types::ToldRequest;
use crate::api::client::send_quiet;
use crate::api::client::ApiError;
use crate::api::own_brand_calls::create_own_brand;
use crate::api::word_store::save_words;
use crate::browser::open_address;
use crate::views::account::attempt::Problem;
use crate::views::landing::read_shop_address;
use crate::views::landing::ShopAddress;

pub const WORDS: &str = "new-brand";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NewBrand {
    Site(String),
    Told {
        name: String,
        offer: String,
        #[serde(default)]
        way: String,
    },
}

fn validate_told(name: &str, offer: &str) -> Result<(), Problem> {
    if name.trim().is_empty() {
        return Err(Problem::build("Write the name of the brand", ""));
    }
    if offer.trim().is_empty() {
        return Err(Problem::build("Write what the brand sells", ""));
    }
    Ok(())
}

impl NewBrand {
    pub fn format_name(&self) -> String {
        match self {
            Self::Site(address) => match read_shop_address(address) {
                ShopAddress::Website(host) => host,
                _ => address.trim().to_string(),
            },
            Self::Told { name, .. } => name.trim().to_string(),
        }
    }

    pub const fn get_word(&self) -> &'static str {
        match self {
            Self::Site(_) => "address",
            Self::Told { .. } => "name",
        }
    }

    pub fn validate(&self) -> Result<(), Problem> {
        let address = match self {
            Self::Site(address) => address,
            Self::Told { name, offer, .. } => return validate_told(name, offer),
        };
        match read_shop_address(address) {
            ShopAddress::Website(_) => Ok(()),
            ShopAddress::Social => Err(Problem::build(
                "kilat cannot read this page",
                "Tap \"The brand has no website\"",
            )),
            _ => Err(Problem::build("Write it like yourshop.com", "")),
        }
    }
}

async fn send_brand(wanted: NewBrand) -> Result<(), ApiError> {
    match wanted {
        NewBrand::Site(address) => send_quiet("/brand/site", &SiteRequest { address }).await,
        NewBrand::Told { name, offer, way } => {
            let way_to_buy = way;
            let told = ToldRequest {
                name,
                offer,
                way_to_buy,
            };
            send_quiet("/brand/told", &told).await
        }
    }
}

pub fn save_new_brand(wanted: &NewBrand) {
    save_words(WORDS, wanted);
}

pub async fn start_brand(wanted: NewBrand) -> Result<(), Problem> {
    wanted.validate()?;
    create_own_brand().await?;
    let _ = send_brand(wanted).await;
    open_address("/welcome");
    Ok(())
}

#[cfg(test)]
#[path = "wanted_brand_tests.rs"]
mod tests;
