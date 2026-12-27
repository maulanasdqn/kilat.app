use chrono::DateTime;
use chrono_tz::Tz;
use uuid::Uuid;

use super::post_mail::Letter;
use crate::domain::account::MemberRole;
use crate::domain::mail_page::{MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::post::Post;
use crate::domain::weekly_posts::FewReason;

const TITLE: &str = "kilat made no posts this week";
const PLANS_PAGE: &str = "/settings/credits/plans";
const CREDITS_PAGE: &str = "/settings/credits/empty";
pub const BILL_PAGE: &str = "/settings/credits/payment";
pub const SEE_BILL: &str = "See the bill";
const WEEKLY_PAGE: &str = "/publish/weekly";
const CREATE_PAGE: &str = "/create";
pub const BRANDS_PAGE: &str = "/explorer/brands";
const IDEAS_PAGE: &str = "/publish/ideas";
const OWN_IDEA: &str = "Add my own idea";
pub const FOLLOW: &str = "Follow a brand";
const END: &str = "You get this email because kilat makes your posts each week. \
    You can stop it on the page Publish";

pub struct EmptyWeek<'a> {
    pub workspace_id: Uuid,
    pub role: MemberRole,
    pub reason: FewReason,
    pub can_add: bool,
    pub can_follow: bool,
    pub has_open_bill: bool,
    pub opens_at: Option<DateTime<Tz>>,
    pub waiting: &'a [Post],
}

struct EmptyWords {
    title: String,
    text: String,
    label: &'static str,
    page: String,
}

fn build_pay_words(
    role: MemberRole,
    (text, label, page): (&'static str, &'static str, &str),
) -> EmptyWords {
    let (label, page) = match role {
        MemberRole::Owner => (label, page),
        MemberRole::Editor => ("Ask the owner", WEEKLY_PAGE),
    };
    EmptyWords {
        title: TITLE.to_string(),
        text: text.to_string(),
        label,
        page: page.to_string(),
    }
}

fn build_wait_words(waiting: &[Post]) -> EmptyWords {
    let page = waiting
        .first()
        .map(|post| format!("/create/posts/{}", post.id));
    let page = page.unwrap_or_else(|| CREATE_PAGE.to_string());
    if waiting.len() == 1 {
        return EmptyWords {
            title: "Your post still waits for you".to_string(),
            text: "Plan it or delete it. Then kilat makes new posts on the next Monday".to_string(),
            label: "Read my post",
            page,
        };
    }
    EmptyWords {
        title: format!("Your {} posts still wait for you", waiting.len()),
        text: "Plan them or delete them. Then kilat makes new posts on the next Monday".to_string(),
        label: "Read the first one",
        page,
    }
}

fn build_short_words(opens_at: Option<DateTime<Tz>>) -> EmptyWords {
    let next = opens_at.map(|day| format!(". New credits come on {}", day.format("%B %-d")));
    EmptyWords {
        title: TITLE.to_string(),
        text: format!(
            "Your credits are too low for one post{}",
            next.unwrap_or_default()
        ),
        label: "See my weekly posts",
        page: WEEKLY_PAGE.to_string(),
    }
}

impl EmptyWeek<'_> {
    fn find_bill_words(&self) -> Option<EmptyWords> {
        let text = match self.reason {
            FewReason::Credits => {
                "Your credits are too low for one post. New credits come after the payment"
            }
            FewReason::PlanOver => {
                "Your plan stopped, because the payment did not work. It starts again right after the payment"
            }
            _ => return None,
        };
        let words = (text, SEE_BILL, BILL_PAGE);
        self.has_open_bill
            .then(|| build_pay_words(self.role, words))
    }

    fn build_idea_words(&self) -> EmptyWords {
        let build = |title: &str, (text, label, page): (&str, &'static str, &str)| EmptyWords {
            title: title.to_string(),
            text: text.to_string(),
            label,
            page: page.to_string(),
        };
        if self.reason == FewReason::Picture {
            let text = "One is enough to start. Use a photo of your work, your team or your screen";
            let words = (text, "Add a picture", IDEAS_PAGE);
            return build("Your posts wait for a picture", words);
        }
        if self.can_follow {
            let text = "It has no new idea for you now. Follow one more brand, and kilat uses its ads for new ideas";
            return build(TITLE, (text, FOLLOW, BRANDS_PAGE));
        }
        let text = "It has no new idea for you now. Add your own idea, and kilat writes the post";
        build(TITLE, (text, OWN_IDEA, IDEAS_PAGE))
    }

    fn build_words(&self) -> EmptyWords {
        if let Some(words) = self.find_bill_words() {
            return words;
        }
        match self.reason {
            FewReason::Waiting => build_wait_words(self.waiting),
            FewReason::Credits if !self.can_add => build_short_words(self.opens_at),
            FewReason::Credits => build_pay_words(
                self.role,
                (
                    "Your credits are too low for one post. With more credits, kilat makes your posts on the next Monday",
                    "Get more credits",
                    CREDITS_PAGE,
                ),
            ),
            FewReason::TrialOver => build_pay_words(
                self.role,
                (
                    "Your trial is over. With a plan, kilat makes your posts on the next Monday",
                    "Choose a plan",
                    PLANS_PAGE,
                ),
            ),
            FewReason::PlanOver => build_pay_words(
                self.role,
                (
                    "Your plan is over. With a new plan, kilat makes your posts on the next Monday",
                    "Choose a plan",
                    PLANS_PAGE,
                ),
            ),
            FewReason::Picture | FewReason::Ideas => self.build_idea_words(),
        }
    }
}

impl Letter {
    pub fn build_empty_mail(&self, week: &EmptyWeek) -> Mail {
        let words = week.build_words();
        let button = self.build_brand_link(week.workspace_id, (words.label, &words.page));
        let has_link = week.reason == FewReason::Ideas && week.can_follow;
        let own = (OWN_IDEA, IDEAS_PAGE);
        let own = has_link.then(|| self.build_brand_link(week.workspace_id, own));
        let subject = words.title.replacen("Your", "your", 1);
        let page = MailPage::default()
            .add_part(MailPart::Title(words.title))
            .add_part(MailPart::Text(words.text))
            .add_part(MailPart::Button(button))
            .add_parts(own.map(MailPart::Second))
            .add_part(MailPart::End(END.to_string()));
        self.build_mail(&subject, page)
    }
}

#[cfg(test)]
#[path = "empty_week_mail_tests.rs"]
mod tests;
