use uuid::Uuid;

use super::post_mail::Letter;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::marketing::Ad;
use crate::domain::week_change::find_ad_name;

pub const LONG_DAYS: i64 = 30;
const FREE_LINE: &str =
    "Free in your trial. You read it first, and nothing goes out before your yes";
const ONCE_LINE: &str = "You get this email one time, because you have no post yet";
const SITE_LINE: &str = "kilat reads your website and finds ads for what you sell";

fn format_title(ad: &Ad) -> String {
    match ad.days_running {
        Some(1) => "This ad has run for 1 day".to_string(),
        Some(days) if days > 1 => format!("This ad has run for {days} days"),
        _ => "This ad fits your brand".to_string(),
    }
}

fn format_detail(ad: &Ad) -> String {
    let brand = ad.details.brand.as_deref();
    let brand = brand.filter(|brand| !brand.trim().is_empty());
    let source = match (find_ad_name(ad), brand) {
        (Some(name), Some(brand)) => format!("{name} from {brand}. "),
        (Some(name), None) => format!("{name}. "),
        (None, Some(brand)) => format!("It is from {brand}. "),
        (None, None) => String::new(),
    };
    format!("{source}Make your own version, with your product")
}

impl Letter {
    pub fn build_first_mail(&self, workspace_id: Uuid, ad: &Ad) -> Mail {
        let path = format!("/create/ad/{}", ad.id);
        let button = self.build_brand_link(workspace_id, ("Make my version", &path));
        let subject = if ad.days_running >= Some(LONG_DAYS) {
            "start from an ad that lasts"
        } else {
            "start from an ad that fits"
        };
        let page = MailPage::default()
            .add_parts(self.find_ad_picture(ad))
            .add_part(MailPart::Title(format_title(ad)))
            .add_part(MailPart::Text(format_detail(ad)))
            .add_part(MailPart::Button(button))
            .add_part(MailPart::Note(FREE_LINE.to_string()))
            .add_part(MailPart::End(ONCE_LINE.to_string()));
        self.build_mail(subject, page)
    }

    pub fn build_start_mail(&self) -> Mail {
        let site = self.site_url.trim_end_matches('/');
        let button = MailLink::new("Start with my website", format!("{site}/welcome"));
        let title = "See three ads that fit your brand";
        let page = MailPage::default()
            .add_part(MailPart::Title(title.to_string()))
            .add_part(MailPart::Text(SITE_LINE.to_string()))
            .add_part(MailPart::Button(button))
            .add_part(MailPart::Note(FREE_LINE.to_string()))
            .add_part(MailPart::End(ONCE_LINE.to_string()));
        self.build_mail("see three ads that fit your brand", page)
    }
}

#[cfg(test)]
#[path = "first_mail_tests.rs"]
mod tests;
