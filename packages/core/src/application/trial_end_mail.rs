use super::trial_mail::{format_posts, TrialLetter};
use crate::domain::mail_page::{MailLink, MailOffer, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::plan_offer::format_money;

const OPEN_LINE: &str = "You pay nothing. You can read and download your posts at any time";
const LAST_LINE: &str = "This is the last email about your trial";

impl TrialLetter<'_> {
    fn build_offer(&self, site: &str) -> MailOffer {
        let price = format_money(self.offer.cents, self.currency);
        let posts = self.offer.credits / self.post_credits.max(1);
        MailOffer {
            title: "Do you want to write more?".to_string(),
            text: format!("Starter costs {price} a month, for about {posts} posts"),
            action: MailLink::new("See the plans", format!("{site}/settings/credits/plans")),
        }
    }

    pub fn build_end_mail(&self, pictures: Vec<String>) -> Mail {
        let site = self.letter.site_url.trim_end_matches('/');
        let posts = format_posts(self.posts);
        let (state, label) = match self.posts {
            1 => ("post is still here".to_string(), "See my post".to_string()),
            _ => (format!("{posts} are still here"), format!("See my {posts}")),
        };
        let button = MailLink::new(label, format!("{site}/create/posts"));
        let choose = MailLink::new("Choose your emails", format!("{site}/settings?part=emails"));
        let pictures = (!pictures.is_empty()).then_some(MailPart::Pictures(pictures));
        let page = MailPage::default()
            .add_parts(pictures)
            .add_part(MailPart::Title(format!("Your trial ended. Your {state}")))
            .add_part(MailPart::Text(OPEN_LINE.to_string()))
            .add_part(MailPart::Button(button))
            .add_part(MailPart::Offer(self.build_offer(site)))
            .add_part(MailPart::End(LAST_LINE.to_string()))
            .add_part(MailPart::Link(choose));
        self.letter.build_last_mail(&format!("your {state}"), &page)
    }
}

#[cfg(test)]
#[path = "trial_end_mail_tests.rs"]
mod tests;
