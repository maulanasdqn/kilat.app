use crate::api::idea_types::BatchIdea;
use crate::api::idea_types::IdeaReason;
use crate::api::idea_types::ProductAngle;
use crate::api::idea_types::WeekIdea;
use crate::api::post_types::PostProduct;
use crate::views::week::idea_words::format_idea_title;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenIdea {
    pub key: String,
    pub reason: Option<IdeaReason>,
    pub words: Option<String>,
    pub product: Option<PostProduct>,
    pub ad_id: Option<String>,
    pub like_id: Option<String>,
    pub question_id: Option<String>,
    pub image_key: Option<String>,
    pub is_changed: bool,
    pub has_cards: bool,
}

impl From<WeekIdea> for ChosenIdea {
    fn from(idea: WeekIdea) -> Self {
        Self {
            has_cards: idea.has_cards(),
            key: idea.key,
            reason: Some(idea.reason),
            words: None,
            product: idea.product,
            ad_id: idea.ad_id,
            like_id: idea.like_id,
            question_id: idea.question_id,
            image_key: idea.picture.map(|picture| picture.image_key),
            is_changed: false,
        }
    }
}

impl ChosenIdea {
    pub fn build_own(number: usize) -> Self {
        Self {
            key: format!("own:{number}"),
            reason: None,
            words: None,
            product: None,
            ad_id: None,
            like_id: None,
            question_id: None,
            image_key: None,
            is_changed: false,
            has_cards: false,
        }
    }

    pub fn is_own(&self) -> bool {
        self.reason.is_none()
    }

    pub fn format_title(&self) -> String {
        let product = self.product.as_ref().map(|product| product.title.as_str());
        let found = self.reason.as_ref();
        let found = found.map(|reason| format_idea_title(reason, product));
        self.words.clone().or(found).unwrap_or_default()
    }

    pub fn set_words(&mut self, words: &str) {
        let words = words.trim();
        let is_same = !self.is_own() && self.words.is_none() && words == self.format_title();
        self.words = (!is_same).then(|| words.to_string());
    }

    pub fn set_product(&mut self, product: PostProduct) {
        let is_same = self
            .product
            .as_ref()
            .is_some_and(|old| old.id == product.id);
        let is_about_product = matches!(
            self.reason,
            Some(
                IdeaReason::NewProduct { .. }
                    | IdeaReason::BackInStock { .. }
                    | IdeaReason::QuietProduct { .. }
            )
        );
        if is_about_product && !is_same {
            let angle = match self.reason {
                Some(IdeaReason::QuietProduct { angle, .. }) if angle != ProductAngle::Gift => {
                    angle
                }
                _ => ProductAngle::Reason,
            };
            self.reason = Some(IdeaReason::QuietProduct {
                place: None,
                angle,
                last_days: None,
                is_again: false,
            });
            self.is_changed = true;
        }
        self.product = Some(product);
    }

    fn find_angle(&self) -> Option<ProductAngle> {
        match self.reason.as_ref()? {
            IdeaReason::QuietProduct { angle, .. } | IdeaReason::Subject { angle, .. } => {
                Some(*angle)
            }
            _ => None,
        }
    }

    fn build_theme(&self) -> Option<String> {
        let is_about_shop = matches!(
            self.reason,
            Some(
                IdeaReason::NewProduct { .. }
                    | IdeaReason::BackInStock { .. }
                    | IdeaReason::QuietProduct { .. }
                    | IdeaReason::Subject { .. }
            )
        );
        (is_about_shop && self.words.is_none()).then(|| self.format_title())
    }

    pub fn build_request(&self) -> BatchIdea {
        BatchIdea {
            title: self.format_title(),
            ad_id: self.ad_id.clone(),
            idea: self.words.clone(),
            theme: self.build_theme(),
            like_id: self.like_id.clone(),
            question_id: self.question_id.clone(),
            angle: self.find_angle(),
            product_id: self.product.as_ref().and_then(|product| product.id.clone()),
            image_key: self.image_key.clone(),
            has_cards: self.has_cards,
        }
    }
}

#[cfg(test)]
#[path = "chosen_tests.rs"]
mod tests;
