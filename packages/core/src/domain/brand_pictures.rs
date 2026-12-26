use chrono::{DateTime, Utc};

use super::brand_subject::BrandSubject;
use super::post::{Post, PostProduct};
use super::post_batch::BatchIdea;
use super::post_picture::PostPicture;
use super::week_idea::{IdeaSources, WeekIdea};

fn find_last_use(posts: &[Post], key: &str) -> Option<DateTime<Utc>> {
    let used = posts
        .iter()
        .filter(|post| post.product.image_key.as_deref() == Some(key));
    used.map(|post| post.created_at).max()
}

pub fn select_pictures(wanted: &[Option<&str>], rows: &[PostPicture]) -> Vec<Option<PostPicture>> {
    let is_free = |row: &&PostPicture| !wanted.contains(&Some(row.image_key.as_str()));
    let mut free = rows.iter().filter(is_free).chain(rows.iter().cycle());
    let find = |key: Option<&str>| {
        let found = rows.iter().find(|row| Some(row.image_key.as_str()) == key);
        found.or_else(|| free.next()).cloned()
    };
    wanted.iter().copied().map(find).collect()
}

pub fn set_batch_pictures(ideas: &mut [BatchIdea], rows: &[PostPicture]) {
    let wanted: Vec<Option<&str>> = ideas.iter().map(|idea| idea.image_key.as_deref()).collect();
    let chosen = select_pictures(&wanted, rows);
    for (idea, picture) in ideas.iter_mut().zip(chosen) {
        idea.image_key = picture.map(|picture| picture.image_key);
    }
}

impl BrandSubject {
    pub fn list_pictures(&self, posts: &[Post]) -> Vec<PostPicture> {
        let own = self.pictures.iter().map(|key| PostPicture {
            image_key: key.clone(),
            image_url: None,
        });
        let mut rows: Vec<PostPicture> = Vec::new();
        for row in own.chain(self.site_pictures.iter().cloned()) {
            if !rows.iter().any(|known| known.image_key == row.image_key) {
                rows.push(row);
            }
        }
        rows.sort_by_cached_key(|row| find_last_use(posts, &row.image_key));
        rows
    }

    pub fn build_product(&self, picture: &PostPicture) -> Option<PostProduct> {
        let title = self.words.text.clone();
        (!title.is_empty()).then(|| {
            picture.build_shown(PostProduct {
                title,
                description: self.words.format_price(),
                ..PostProduct::default()
            })
        })
    }
}

impl PostPicture {
    #[must_use]
    pub fn build_shown(&self, product: PostProduct) -> PostProduct {
        let is_own = self.image_url.is_none();
        PostProduct {
            image_key: is_own.then(|| self.image_key.clone()),
            image_url: self.image_url.clone(),
            ..product
        }
    }
}

impl IdeaSources {
    pub(super) fn set_pictures(&self, ideas: &mut [WeekIdea]) {
        let mut bare: Vec<&mut WeekIdea> = ideas
            .iter_mut()
            .filter(|idea| idea.product_id.is_none())
            .collect();
        let chosen = select_pictures(&vec![None; bare.len()], &self.pictures);
        for (idea, picture) in bare.iter_mut().zip(chosen) {
            idea.picture = picture;
        }
    }
}

#[cfg(test)]
#[path = "brand_pictures_tests.rs"]
mod tests;
