use super::post_mail::build_subject;
use crate::domain::credit::PlanKind;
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
            Self::TrialOver => "The free trial ended.",
            Self::PlanOver => "The plan ended.",
            Self::Credits(PlanKind::Trial) => "The trial has too few credits left to write it.",
            Self::Credits(_) => "The plan has too few credits left to write it.",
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
                "If you do nothing, your plan stays the same."
            }
            _ => "If you do nothing, you pay nothing.",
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
             posts. Cancel when you want.\n\n"
        )
    }
}

impl AskLetter<'_> {
    fn write_idea(&self) -> String {
        let Some(idea) = self.idea else {
            return String::new();
        };
        let product = self.product.map(|name| format!("{name}\n"));
        format!("\"{idea}\"\n{}\n", product.unwrap_or_default())
    }

    fn build_link(&self, path: &str) -> String {
        format!("{}{path}", self.site_url.trim_end_matches('/'))
    }

    pub fn build_ask_mail(
        &self,
        (to, person): (&str, &str),
        (reason, offer): (AskReason, Option<&OfferLine>),
    ) -> Mail {
        let (title, work, rest) = if self.idea.is_some() {
            let work = "works on this idea in your workspace.";
            (
                "A new post waits for your plan.",
                work,
                " The idea stays in kilat.",
            )
        } else {
            let work = "wants to write posts in your workspace.";
            ("Your team asks for a plan.", work, "")
        };
        let text = format!(
            "{title}\n\n{person} {work} {}\n\n{}{}See the plans:\n{}\n\n{}{rest}\n",
            reason.write_line(),
            self.write_idea(),
            offer.map(OfferLine::write).unwrap_or_default(),
            self.build_link(reason.get_plans_path()),
            reason.write_end(),
        );
        let subject = match self.brand {
            "" => "Your team wants to write a post".to_string(),
            brand => format!("Your team wants to write a post for {brand}"),
        };
        Mail {
            to: to.to_string(),
            subject,
            text,
            stop_link: None,
        }
    }

    pub fn build_open_mail(&self, to: &str) -> Mail {
        let link = self.build_link("/create/idea");
        let text = format!(
            "You can write your post now.\n\nYour workspace has credits again.\n\n{}\
             Open it in kilat:\n{link}\n\nYou get this email because you asked the owner for a \
             plan.\n",
            self.write_idea()
        );
        Mail {
            to: to.to_string(),
            subject: build_subject(self.brand, "you can write your post now"),
            text,
            stop_link: None,
        }
    }
}

#[cfg(test)]
#[path = "ask_mail_tests.rs"]
mod tests;
