use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::error::DomainError;
use super::media::{build_image_key, is_public_key};
use super::post::{Post, PostProduct};

const POST_OUT: &str = "This post went out already. Its picture stays the same.";
const POST_SENDS: &str = "kilat posts this now. Wait until it is out.";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct PostPicture {
    pub image_key: String,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, utoipa::ToSchema)]
pub struct PictureChoice {
    pub own: Vec<PostPicture>,
    pub shop: Vec<PostPicture>,
}

impl PostPicture {
    pub fn build_linked(url: &str) -> Self {
        Self {
            image_key: build_image_key(url),
            image_url: Some(url.to_string()),
        }
    }
}

fn get_plain_link(url: &str) -> &str {
    url.split('?').next().unwrap_or(url)
}

impl PostProduct {
    fn list_shop_photos(&self) -> Vec<&str> {
        let mut photos: Vec<&str> = Vec::new();
        for url in self.image_url.iter().chain(&self.photos) {
            let is_known = |photo: &&str| get_plain_link(photo) == get_plain_link(url);
            if !photos.iter().any(is_known) {
                photos.push(url);
            }
        }
        photos
    }

    pub fn find_shop_photo(&self, key: &str) -> Option<&str> {
        let mut photos = self.list_shop_photos().into_iter();
        photos.find(|url| build_image_key(url) == key)
    }
}

impl PictureChoice {
    pub fn build(product: &PostProduct, brand_rows: Vec<PostPicture>) -> Self {
        let photos = product.list_shop_photos().into_iter();
        let shop: Vec<PostPicture> = photos.map(PostPicture::build_linked).collect();
        let current = product.image_key.iter().filter(|key| is_public_key(key));
        let mut own: Vec<PostPicture> = Vec::new();
        let current = current.map(|key| PostPicture {
            image_key: key.clone(),
            image_url: None,
        });
        for picture in current.chain(brand_rows) {
            let is_known = |row: &PostPicture| row.image_key == picture.image_key;
            if !shop.iter().chain(&own).any(is_known) {
                own.push(picture);
            }
        }
        Self { own, shop }
    }

    pub fn has_picture(&self, key: &str) -> bool {
        let mut rows = self.own.iter().chain(&self.shop);
        rows.any(|row| row.image_key == key)
    }
}

impl Post {
    pub fn is_out(&self) -> bool {
        self.used_at.is_some() || !self.posted.is_empty()
    }

    pub fn validate_new_picture(&self, now: DateTime<Utc>) -> Result<(), DomainError> {
        if self.is_out() {
            return Err(DomainError::AlreadyExists(POST_OUT.to_string()));
        }
        if self.is_sending(now) {
            return Err(DomainError::AlreadyExists(POST_SENDS.to_string()));
        }
        Ok(())
    }

    #[must_use]
    pub fn build_with_picture(self, image_key: &str) -> Self {
        let product = PostProduct {
            image_key: Some(image_key.to_string()),
            ..self.product
        };
        Self { product, ..self }
    }
}

#[cfg(test)]
#[path = "post_picture_tests.rs"]
mod tests;
