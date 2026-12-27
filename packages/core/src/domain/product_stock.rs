use serde::{Deserialize, Serialize};

use super::marketing::ProductDraft;
use super::post::PostProduct;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(default)]
pub struct ProductStock {
    pub is_sold_out: bool,
    pub has_more_prices: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lowest_price: Option<i64>,
}

impl ProductDraft {
    pub fn is_open(&self) -> bool {
        !self.stock.is_sold_out
    }
}

impl PostProduct {
    pub fn format_shown_price(&self) -> Option<String> {
        let price = self.format_price()?;
        Some(if self.stock.has_more_prices {
            format!("From {price}")
        } else {
            price
        })
    }
}

#[cfg(test)]
#[path = "product_stock_tests.rs"]
mod tests;
