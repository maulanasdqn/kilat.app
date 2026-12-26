use serde::Deserialize;

use crate::api::picture_calls::PostPicture;
use crate::api::post_types::PostProduct;

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct OwnProducts {
    pub is_reading: bool,
    pub products: Vec<PostProduct>,
    #[serde(default)]
    pub count: usize,
    #[serde(default)]
    pub subject: BrandSubject,
}

impl OwnProducts {
    pub fn is_bare(&self) -> bool {
        self.products.is_empty() && !self.is_reading
    }

    pub fn must_add_picture(&self) -> bool {
        self.is_bare() && self.subject.pictures.is_empty()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct BrandSubject {
    pub text: String,
    pub price: String,
    pub example: String,
    pub pictures: Vec<String>,
    pub site_pictures: Vec<PostPicture>,
    pub website: String,
}

impl BrandSubject {
    pub fn list_pictures(&self, added: &[String]) -> Vec<PostPicture> {
        let own = added.iter().chain(&self.pictures).map(|key| PostPicture {
            image_key: key.clone(),
            image_url: None,
        });
        let mut rows: Vec<PostPicture> = Vec::new();
        for row in own.chain(self.site_pictures.iter().cloned()) {
            if !rows.iter().any(|known| known.image_key == row.image_key) {
                rows.push(row);
            }
        }
        rows
    }
}
