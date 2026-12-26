use super::post::PostProduct;
use super::post_batch::BatchIdea;
use super::post_lesson::PostOpening;
use super::product_angle::ProductAngle;
use super::week_idea::{IdeaReason, WeekIdea};

fn format_lesson(opening: PostOpening, subject: &str) -> String {
    match opening {
        PostOpening::Question => format!("Ask a question about {subject}"),
        PostOpening::Number => format!("Start with a number about {subject}"),
        PostOpening::Plain => format!("Say one simple thing about {subject}"),
    }
}

fn format_angle(angle: ProductAngle, name: &str) -> String {
    match angle {
        ProductAngle::Reason => format!("Say why people buy {name}"),
        ProductAngle::Use => format!("Show how to use {name}"),
        ProductAngle::Question => format!("Answer one question about {name}"),
        ProductAngle::Detail => format!("Show one detail of {name}"),
        ProductAngle::Gift => format!("Say who {name} is a good gift for"),
    }
}

impl WeekIdea {
    fn format_title(&self, product: Option<&PostProduct>) -> String {
        let title = product.map(|product| product.title.as_str());
        let name = title.unwrap_or("your product");
        match &self.reason {
            IdeaReason::Lesson { opening, .. } => {
                format_lesson(*opening, title.unwrap_or("your brand"))
            }
            IdeaReason::NewProduct { .. } => format!("Show the new {name}"),
            IdeaReason::Ad { line, .. } => format!("Your version of “{line}”"),
            IdeaReason::QuietProduct { angle, .. } => format_angle(*angle, name),
            IdeaReason::Subject { line } => format!("Say why people choose {line}"),
            IdeaReason::BestPost { line, .. } => format!("Another post like “{line}”"),
        }
    }

    pub fn build_batch_idea(&self, product: Option<&PostProduct>) -> BatchIdea {
        let title = self.format_title(product);
        let is_about_shop = matches!(
            self.reason,
            IdeaReason::NewProduct { .. }
                | IdeaReason::QuietProduct { .. }
                | IdeaReason::Subject { .. }
        );
        BatchIdea {
            theme: is_about_shop.then(|| title.clone()),
            title,
            ad_id: self.ad_id,
            like_id: self.like_id,
            product_id: self.product_id,
            image_key: self.picture.as_ref().map(|row| row.image_key.clone()),
            ..BatchIdea::default()
        }
    }
}

#[cfg(test)]
#[path = "week_idea_words_tests.rs"]
mod tests;
