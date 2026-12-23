use serde::Deserialize;

use crate::api::ad_types::Ad;
use crate::api::ad_types::Advertiser;
use crate::api::shop_types::ShopSummary;
use crate::api::types::Product;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SearchResults {
    #[serde(default)]
    pub query: String,
    pub shops: Vec<ShopSummary>,
    pub ads: Vec<Ad>,
    pub advertisers: Vec<Advertiser>,
    pub products: Vec<Product>,
}

impl SearchResults {
    pub fn is_empty(&self) -> bool {
        self.shops.is_empty()
            && self.ads.is_empty()
            && self.advertisers.is_empty()
            && self.products.is_empty()
    }
}
