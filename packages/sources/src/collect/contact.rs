use kilat_core::domain::company_contact::{CompanySite, ContactPage, FoundAddress};
use kilat_core::domain::entity::ScrapeJobRequest;
use kilat_core::domain::port::Result;
use serde_json::Value;

use super::page_value::{is_web_url, read_script_value, read_text};
use super::{build_page_request, shopify, SourcePlan};

const SCRIPT: &str = include_str!("scripts/contact.js");
const SETTLE_MS: u32 = 1_000;
const MAX_ADDRESSES: usize = 40;
const MAX_TEXTS: usize = 60;

pub fn build_contact_request(domain: &str) -> Result<ScrapeJobRequest> {
    let plan = SourcePlan {
        url: shopify::build_url(domain)?,
        script: Some(SCRIPT.to_string()),
        wait_for_api: None,
    };
    Ok(ScrapeJobRequest {
        wait_ms: SETTLE_MS,
        ..build_page_request(plan)
    })
}

fn read_page(name: &str) -> ContactPage {
    match name {
        "contact" => ContactPage::Contact,
        "home" => ContactPage::Home,
        "about" => ContactPage::About,
        _ => ContactPage::Other,
    }
}

fn read_address(row: &Value) -> Option<FoundAddress> {
    Some(FoundAddress {
        address: read_text(row, "/address")?.to_lowercase(),
        page: read_page(&read_text(row, "/page")?),
        page_url: read_text(row, "/url").filter(|url| is_web_url(url))?,
    })
}

pub fn read_contact(extracted: &Value) -> Result<CompanySite> {
    let value = read_script_value(extracted)?;
    let list_rows = |name: &str| value.get(name).and_then(Value::as_array).into_iter();
    let addresses = list_rows("addresses").flatten().take(MAX_ADDRESSES);
    let texts = list_rows("texts").flatten().take(MAX_TEXTS);
    Ok(CompanySite {
        host: read_text(&value, "/host"),
        name: read_text(&value, "/name"),
        country: None,
        addresses: addresses.filter_map(read_address).collect(),
        texts: texts
            .filter_map(Value::as_str)
            .map(str::to_string)
            .collect(),
    })
}
