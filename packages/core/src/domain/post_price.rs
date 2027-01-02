use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

use super::post::{Post, PostClaim, PostProduct, PostState};
use super::post_check::list_sentences;
use super::post_video::VideoWords;
use super::price_text::{has_price, replace_price, PriceChange};
use super::product_stock::ProductStock;

const FRESH_HOURS: i64 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum PriceDoubt {
    Changed,
    Unread,
    Gone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ClaimPrice {
    pub doubt: PriceDoubt,
    pub said: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProductRead {
    Found {
        price: i64,
        choices: String,
        description: String,
        photos: Vec<String>,
        stock: ProductStock,
    },
    Gone,
    Unread,
}

impl PostProduct {
    pub fn is_known(&self) -> bool {
        !self.title.is_empty()
    }

    pub fn build_text(&self) -> String {
        let choices = self.choices.as_deref().unwrap_or_default();
        let texts = [self.description.as_str(), choices].into_iter();
        let texts: Vec<&str> = texts.filter(|text| !text.is_empty()).collect();
        texts.join("\n")
    }

    pub fn is_price_fresh(&self, now: DateTime<Utc>) -> bool {
        let limit = now - Duration::hours(FRESH_HOURS);
        self.price_read_at.is_some_and(|read_at| read_at > limit)
    }

    #[must_use]
    pub fn build_read(self, read: &ProductRead, now: DateTime<Utc>) -> Self {
        let ProductRead::Found {
            price,
            choices,
            description,
            photos,
            stock,
        } = read
        else {
            return self;
        };
        Self {
            price: Some(*price),
            choices: Some(choices.clone()),
            description: if description.is_empty() {
                self.description
            } else {
                description.clone()
            },
            photos: photos.clone(),
            price_read_at: Some(now),
            stock: *stock,
            ..self
        }
    }

    fn has_price_in(&self, text: &str) -> bool {
        let currency = self.currency.as_str();
        self.price
            .is_some_and(|price| has_price(text, (price, currency)))
    }
}

impl Post {
    fn has_shop_price(&self) -> bool {
        let product = &self.product;
        let is_open = self.state == PostState::Ready && product.link.is_some();
        let mut claims = self.claims.iter().chain(&self.video.claims);
        let has_doubt = claims.any(|claim| claim.price.is_some());
        let video = self.video.sentences.iter().map(String::as_str);
        let mut parts = self.words.list_parts().into_iter().chain(video);
        is_open && !has_doubt && parts.any(|part| product.has_price_in(part))
    }

    pub fn is_price_old(&self, now: DateTime<Utc>) -> bool {
        !self.product.is_price_fresh(now) && self.has_shop_price()
    }

    pub fn find_price_end(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        let end = self.product.price_read_at? + Duration::hours(FRESH_HOURS);
        (end > now && self.has_shop_price()).then_some(end)
    }
}

fn build_changed_claim(
    (sentence, old): (&str, Option<PostClaim>),
    change: PriceChange,
) -> PostClaim {
    let Some(old) = old else {
        let new = replace_price(sentence, change);
        return PostClaim {
            is_own: new.is_none(),
            true_sentence: new,
            ..PostClaim::build(sentence)
        };
    };
    let new = old.true_sentence.as_deref();
    let new = new.map(|text| replace_price(text, change).unwrap_or_else(|| text.to_string()));
    PostClaim {
        true_sentence: new,
        ..old
    }
}

fn find_doubt(read: &ProductRead, said: i64) -> Option<PriceDoubt> {
    match read {
        ProductRead::Found { price, .. } if *price == said => None,
        ProductRead::Found { .. } => Some(PriceDoubt::Changed),
        ProductRead::Unread => Some(PriceDoubt::Unread),
        ProductRead::Gone => Some(PriceDoubt::Gone),
    }
}

fn build_price_claim(
    (post, product): (&Post, &PostProduct),
    (sentence, old): (&str, Option<PostClaim>),
    read: &ProductRead,
) -> Option<PostClaim> {
    let said = post.product.price.unwrap_or_default();
    let Some(doubt) = find_doubt(read, said) else {
        return old;
    };
    let price = Some(ClaimPrice { doubt, said });
    if doubt == PriceDoubt::Changed {
        let change = PriceChange {
            old: said,
            new: product.price.unwrap_or(said),
            currency: &product.currency,
            language: &post.language,
        };
        let claim = build_changed_claim((sentence, old), change);
        return Some(PostClaim { price, ..claim });
    }
    old.or_else(|| {
        Some(PostClaim {
            price,
            is_own: true,
            ..PostClaim::build(sentence)
        })
    })
}

fn list_price_claims(
    (post, product): (&Post, &PostProduct),
    (sentences, claims): (&[String], &[PostClaim]),
    read: &ProductRead,
) -> Vec<PostClaim> {
    let mut known = Vec::new();
    for sentence in sentences {
        let old = claims.iter().find(|claim| claim.sentence == *sentence);
        let old = old.cloned();
        if post.product.has_price_in(sentence) {
            known.extend(build_price_claim((post, product), (sentence, old), read));
        } else {
            known.extend(old);
        }
    }
    known
}

pub fn build_price_post(post: Post, read: &ProductRead, now: DateTime<Utc>) -> Post {
    let product = post.product.clone().build_read(read, now);
    let list_claims = |sentences: &[String], claims: &[PostClaim]| {
        list_price_claims((&post, &product), (sentences, claims), read)
    };
    let claims = list_claims(&list_sentences(&post.words), &post.claims);
    let video = VideoWords {
        claims: list_claims(&post.video.sentences, &post.video.claims),
        sentences: post.video.sentences.clone(),
    };
    let mut proofs = post.proofs.clone();
    proofs.retain(|proof| {
        let mut claims = claims.iter().chain(&video.claims);
        !claims.any(|claim| claim.price.is_some() && claim.sentence == proof.sentence)
    });
    Post {
        product,
        claims,
        proofs,
        video,
        ..post
    }
}

#[cfg(test)]
#[path = "post_price_tests.rs"]
mod tests;
