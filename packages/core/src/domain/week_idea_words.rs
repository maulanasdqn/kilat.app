use super::post::PostProduct;
use super::post_batch::BatchIdea;
use super::post_lesson::PostOpening;
use super::product_angle::ProductAngle;
use super::week_idea::{IdeaReason, WeekIdea};

const PLAIN_NAME: &str = "your product";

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
        ProductAngle::Person => format!("Say who {name} is for"),
        ProductAngle::Moment => format!("Show a good moment for {name}"),
        ProductAngle::Start => format!("Say what to know before you buy {name}"),
        ProductAngle::Gift => format!("Say who {name} is a good gift for"),
    }
}

fn format_brand_angle(angle: ProductAngle, line: &str) -> String {
    match angle {
        ProductAngle::Reason => format!("Say why people choose {line}"),
        ProductAngle::Use => format!("Show how people use {line}"),
        ProductAngle::Person => format!("Say who needs {line}"),
        ProductAngle::Start => format!("Say how to start with {line}"),
        angle => format_angle(angle, line),
    }
}

impl ProductAngle {
    pub fn format_theme(self, product: &PostProduct) -> String {
        if product.title.is_empty() {
            return format_angle(self, PLAIN_NAME);
        }
        if product.link.is_none() {
            return format_brand_angle(self, &product.title);
        }
        format_angle(self, &product.title)
    }
}

impl WeekIdea {
    fn format_title(&self, product: Option<&PostProduct>) -> String {
        let title = product.map(|product| product.title.as_str());
        let name = title.unwrap_or(PLAIN_NAME);
        match &self.reason {
            IdeaReason::Lesson {
                is_carousel: true, ..
            } => format!("Make a carousel about {}", title.unwrap_or("your brand")),
            IdeaReason::Lesson { opening, .. } => {
                format_lesson(*opening, title.unwrap_or("your brand"))
            }
            IdeaReason::NewProduct { .. } => format!("Show the new {name}"),
            IdeaReason::BackInStock { .. } => format!("Say that {name} is back"),
            IdeaReason::Ad { line, .. } => format!("Your version of “{line}”"),
            IdeaReason::QuietProduct { angle, .. } => format_angle(*angle, name),
            IdeaReason::Subject { line, angle, .. } => format_brand_angle(*angle, line),
            IdeaReason::Question { text } => format!("Answer “{text}”"),
            IdeaReason::BestPost { line, .. } => format!("Another post like “{line}”"),
        }
    }

    pub fn build_batch_idea(&self, product: Option<&PostProduct>) -> BatchIdea {
        let title = self.format_title(product);
        let is_about_shop = matches!(
            self.reason,
            IdeaReason::NewProduct { .. }
                | IdeaReason::BackInStock { .. }
                | IdeaReason::QuietProduct { .. }
                | IdeaReason::Subject { .. }
        );
        BatchIdea {
            theme: is_about_shop.then(|| title.clone()),
            title,
            ad_id: self.ad_id,
            like_id: self.like_id,
            product_id: self.product_id,
            question_id: self.question_id,
            angle: self.reason.find_angle(),
            image_key: self.picture.as_ref().map(|row| row.image_key.clone()),
            has_cards: self.is_carousel(),
            ..BatchIdea::default()
        }
    }
}

#[cfg(test)]
#[path = "week_idea_words_tests.rs"]
mod tests;
