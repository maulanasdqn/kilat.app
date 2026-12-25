use serde::Deserialize;

use crate::api::post_types::PostProduct;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct OwnProducts {
    pub is_reading: bool,
    pub products: Vec<PostProduct>,
    #[serde(default)]
    pub subject: BrandSubject,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct BrandSubject {
    pub text: String,
    pub price: String,
    pub example: String,
    pub pictures: Vec<String>,
}
