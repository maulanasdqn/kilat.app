use crate::api::ad_types::Advertiser;
use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Country {
    pub code: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Brand {
    pub countries: Vec<Country>,
}

#[derive(Serialize)]
pub struct CountriesRequest {
    pub countries: Vec<String>,
}

#[derive(Serialize)]
pub struct BrandRequest {
    pub brand: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct FollowedBrand {
    pub brand: String,
    pub shop_id: Option<String>,
    pub landing_domain: Option<String>,
    pub ad_count: i64,
    pub longest_days: Option<i64>,
    pub launch_count: Option<i64>,
}

impl From<Advertiser> for FollowedBrand {
    fn from(row: Advertiser) -> Self {
        Self {
            brand: row.brand,
            shop_id: row.shop_id,
            landing_domain: row.landing_domain,
            ad_count: row.ad_count,
            longest_days: row.longest_days,
            launch_count: None,
        }
    }
}
