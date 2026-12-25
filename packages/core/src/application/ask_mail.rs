use super::post_mail::build_subject;
use crate::domain::credit::PlanKind;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::plan_offer::{format_money, PlanOffer};

const THOUSAND: i64 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AskReason {
    TrialOver,
    PlanOver,
    Credits(PlanKind),
}

pub struct AskLetter<'a> {
    pub site_url: &'a str,
    pub brand: &'a str,
    pub idea: Option<&'a str>,
    pub product: Option<&'a str>,
}

pub struct OfferLine<'a> {
    pub offer: &'a PlanOffer,
    pub currency: &'a str,
    pub post_credits: i64,
}

fn format_thousands(count: i64) -> String {
    if count < THOUSAND {
        return count.to_string();
    }
    format!("{},{:03}", count / THOUSAND, count % THOUSAND)
}

impl AskReason {
    fn write_line(self) -> &'static str {
        match self {
            Self::TrialOver => "The free trial ended",
            Self::PlanOver => "The plan ended",
            Self::Credits(PlanKind::Trial) => "The trial has too few credits left to write it",
            Self::Credits(_) => "The plan has too few credits left to write it",
        }
    }

    pub fn get_plans_path(self) -> &'static str {
        match self {
            Self::TrialOver | Self::PlanOver => "/settings/credits/plans",
            Self::Credits(_) => "/settings/credits/empty",
        }
    }

    fn write_end(self) -> &'static str {
        match self {
            Self::Credits(PlanKind::Starter | PlanKind::Pro) => {
                "If you do nothing, your plan stays the same"
            }
            _ => "If you do nothing, you pay nothing",
        }
    }
}

impl OfferLine<'_> {
    fn write(&self) -> String {
        let name = match self.offer.plan {
            PlanKind::Pro => "Pro",
            _ => "Starter",
        };
        let price = format_money(self.offer.cents, self.currency);
        let (credits, posts) = (
            format_thousands(self.offer.credits),
            self.offer.credits / self.post_credits.max(1),
        );
        format!(
            "{name} costs {price} a month. You get {credits} credits each month, about {posts} \
             posts. Cancel when you want"
        )
    }
}

impl AskLetter<'_> {
    fn build_idea(&self) -> Option<MailPart> {
        let idea = self.idea?;
        Some(MailPart::Panel {
            title: format!("“{idea}”"),
            text: self.product.unwrap_or_default().to_string(),
        })
    }

    fn build_link(&self, label: &str, path: &str) -> MailPart {
        let link = format!("{}{path}", self.site_url.trim_end_matches('/'));
        MailPart::Button(MailLink::new(label, link))
    }

    pub fn build_ask_mail(
        &self,
        (to, person): (&str, &str),
        (reason, offer): (AskReason, Option<&OfferLine>),
    ) -> Mail {
        let (title, work, rest) = if self.idea.is_some() {
            let work = "works on this idea in your workspace.";
            let title = "A new post waits for your plan";
            (title, work, ". The idea stays in kilat")
        } else {
            let work = "wants to write posts in your workspace.";
            ("Your team asks for a plan", work, "")
        };
        let subject = match self.brand {
            "" => "Your team wants to write a post".to_string(),
            brand => format!("Your team wants to write a post for {brand}"),
        };
        let text = format!("{person} {work} {}", reason.write_line());
        MailPage::default()
            .add_part(MailPart::Title(title.to_string()))
            .add_part(MailPart::Text(text))
            .add_parts(self.build_idea())
            .add_parts(offer.map(|offer| MailPart::Text(offer.write())))
            .add_part(self.build_link("See the plans", reason.get_plans_path()))
            .add_part(MailPart::End(format!("{}{rest}", reason.write_end())))
            .build_mail(to, &subject)
    }

    pub fn build_open_mail(&self, to: &str) -> Mail {
        let end = "You get this email because you asked the owner for a plan";
        MailPage::default()
            .add_part(MailPart::Title("You can write your post now".to_string()))
            .add_part(MailPart::Text(
                "Your workspace has credits again".to_string(),
            ))
            .add_parts(self.build_idea())
            .add_part(self.build_link("Open it in kilat", "/create/idea"))
            .add_part(MailPart::End(end.to_string()))
            .build_mail(
                to,
                &build_subject(self.brand, "you can write your post now"),
            )
    }
}

#[cfg(test)]
#[path = "ask_mail_tests.rs"]
mod tests;
