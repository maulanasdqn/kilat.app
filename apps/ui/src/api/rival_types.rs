use serde::Deserialize;

use crate::api::ad_types::Ad;
use crate::api::brand_types::NewsState;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct RivalLook {
    pub state: NewsState,
    pub looked_at: Option<String>,
    pub failed_since: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct RivalShop {
    pub id: String,
    pub drop_count: i64,
    pub since: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SharedWord {
    pub word: String,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct NewGroup {
    pub count: i64,
    pub word: Option<SharedWord>,
    pub ads: Vec<Ad>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct LongGroup {
    pub count: i64,
    pub ads: Vec<Ad>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdOpening {
    Person,
    Offer,
    Question,
    Number,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct OpeningGroup {
    pub opening: AdOpening,
    pub count: i64,
    pub ads: Vec<Ad>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RivalAds {
    pub live_count: i64,
    pub new: NewGroup,
    pub long: LongGroup,
    pub openings: Vec<OpeningGroup>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RivalPage {
    pub brand: String,
    pub is_followed: bool,
    pub look: RivalLook,
    pub landing_domain: Option<String>,
    pub shop: Option<RivalShop>,
    pub total: i64,
    pub has_all_ads: bool,
    pub ads: RivalAds,
}
