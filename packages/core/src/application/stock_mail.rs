use chrono::{DateTime, Utc};

use super::post_mail::{format_planned_time, Letter};
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::media::PictureSize;
use crate::domain::post::Post;
use crate::domain::post_plan::PostPlan;
use crate::domain::post_waiting::{PostTask, WaitingPost};

pub(super) const SAFE_STOP: &str = "Your post did not go out. Nobody saw it.";
const LOOKED: &str = "We looked at your shop before the post went out. It is still here, \
    and nobody saw it.";
const NEW_TIME: &str = "People can buy it again. Choose a new time for your post.";

pub(super) fn format_sold_out(post: &Post) -> String {
    format!("{} is sold out", post.product.title)
}

pub(super) fn format_back(post: &Post) -> String {
    format!("{} is back", post.product.title)
}

impl Letter {
    fn build_stock_page(&self, post: &Post, (title, text): (&str, &str)) -> MailPage {
        let picture = self.find_picture(post, PictureSize::Small);
        MailPage::default()
            .add_parts(picture.map(MailPart::Picture))
            .add_part(MailPart::Title(title.to_string()))
            .add_part(MailPart::Text(text.to_string()))
            .add_part(MailPart::Text(post.format_name()))
    }

    fn build_task_link(&self, post: &Post, (task, label): (PostTask, &str)) -> MailPart {
        let post = post.clone();
        let path = WaitingPost { task, post }.build_path();
        MailPart::Button(MailLink::new(label, format!("{}{path}", self.site_url)))
    }

    pub(super) fn build_sold_out_mail(
        &self,
        (post, plan): (&Post, &PostPlan),
        now: DateTime<Utc>,
    ) -> Mail {
        let title = format_sold_out(post);
        let action = (PostTask::SoldOut, "See what you can do");
        let page = self
            .build_stock_page(post, (&title, LOOKED))
            .add_part(self.build_task_link(post, action))
            .add_part(MailPart::End(format_planned_time(plan, now)));
        self.build_mail(&title, page)
    }

    pub fn build_back_mail(&self, post: &Post) -> Mail {
        let title = format_back(post);
        let action = (PostTask::Back, "Choose a new time");
        let page = self
            .build_stock_page(post, (&title, NEW_TIME))
            .add_part(self.build_task_link(post, action));
        self.build_mail(&title, page)
    }
}

#[cfg(test)]
#[path = "stock_mail_tests.rs"]
mod tests;
