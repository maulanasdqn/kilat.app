use uuid::Uuid;

use super::marketing::Product;
use super::product_type::TypeMatcher;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProductFit {
    pub shop_ids: Vec<Uuid>,
    pub matcher: TypeMatcher,
}

impl ProductFit {
    pub fn is_empty(&self) -> bool {
        self.shop_ids.is_empty() && self.matcher.is_empty()
    }

    pub fn is_followed(&self, product: &Product) -> bool {
        product
            .shop_id
            .is_some_and(|id| self.shop_ids.contains(&id))
    }

    pub fn is_match(&self, product: &Product) -> bool {
        self.is_followed(product) || self.matcher.find_match(&product.details.title).is_some()
    }
}
