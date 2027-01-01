use uuid::Uuid;

use super::post_mail::Letter;
use crate::domain::mail_page::{MailLink, MailPage, MailPart};
use crate::domain::mail_port::Mail;
use crate::domain::marketing::Ad;
use crate::domain::media::{build_picture_link, PictureSize};
use crate::domain::week_change::{find_ad_name, NewAds, WeekChange};

pub(super) const WEEK_END: &str =
    "You get this email on Monday, and only when a competitor changed something";

const NEEDS_END: &str = "On the other days, what needs you comes in its own email";

pub(super) fn format_week_end(end: &str, needs: &[MailPart]) -> String {
    if needs.is_empty() {
        return end.to_string();
    }
    format!("{end}. {NEEDS_END}")
}

fn format_count(count: usize, name: &str) -> String {
    match count {
        1 => format!("1 {name}"),
        count => format!("{count} {name}s"),
    }
}

fn format_change(change: &WeekChange) -> String {
    match change {
        WeekChange::NewAds(new) => {
            format!(
                "{} started {} this week",
                new.brand,
                format_count(new.count, "ad")
            )
        }
        WeekChange::LowerPrices(drop) => {
            let products = format_count(drop.count, "product");
            format!("{} lowered the price of {products}", drop.shop_name)
        }
        WeekChange::LongAd(ad) => {
            let brand = ad.details.brand.as_deref().unwrap_or_default();
            let name = find_ad_name(ad).unwrap_or_else(|| "An ad".to_string());
            let days = ad.days_running.unwrap_or_default();
            format!("{name} from {brand} runs for {days} days now")
        }
    }
}

fn format_subject(change: &WeekChange) -> String {
    let WeekChange::LongAd(ad) = change else {
        return format_change(change);
    };
    let brand = ad.details.brand.as_deref().unwrap_or_default();
    let days = ad.days_running.unwrap_or_default();
    format!("{brand} runs one ad for {days} days now")
}

fn format_detail(new: &NewAds) -> Option<String> {
    let name = find_ad_name(&new.ad)?;
    Some(match (new.count, new.is_closest) {
        (1, _) => name,
        (_, true) => format!("{name} is the closest to what you sell"),
        (_, false) => format!("One of them is {name}"),
    })
}

fn build_action(change: &WeekChange) -> (&'static str, String) {
    match change {
        WeekChange::NewAds(new) => {
            let label = if new.count == 1 {
                "See the ad"
            } else {
                "See one of the ads"
            };
            (label, format!("/explorer/ads/{}", new.ad.id))
        }
        WeekChange::LowerPrices(drop) => (
            "See the prices",
            format!(
                "/explorer/shops/{}/prices/{}",
                drop.shop_id,
                drop.since.timestamp()
            ),
        ),
        WeekChange::LongAd(ad) => ("See why it lasts", format!("/explorer/ads/{}", ad.id)),
    }
}

pub(super) fn build_change_line(
    letter: &Letter,
    workspace_id: Uuid,
    change: &WeekChange,
) -> MailPart {
    let (label, path) = build_action(change);
    MailPart::Line {
        title: format_change(change),
        action: letter.build_brand_link(workspace_id, (label, &path)),
    }
}

impl Letter {
    pub(super) fn build_brand_link(
        &self,
        workspace_id: Uuid,
        (label, path): (&str, &str),
    ) -> MailLink {
        let site = self.site_url.trim_end_matches('/');
        MailLink::new(label, format!("{site}/open/{workspace_id}?to={path}"))
    }

    pub(super) fn find_ad_picture(&self, ad: &Ad) -> Option<MailPart> {
        let key = ad.image_key.as_deref();
        build_picture_link(&self.site_url, key, PictureSize::Wide).map(MailPart::Picture)
    }

    pub fn build_week_mail(
        &self,
        workspace_id: Uuid,
        (changes, needs): (&[WeekChange], Vec<MailPart>),
    ) -> Option<Mail> {
        let (first, others) = changes.split_first()?;
        let (label, path) = match first.find_ad() {
            Some(ad) => ("Make my version", format!("/create/ad/{}", ad.id)),
            None => build_action(first),
        };
        let button = self.build_brand_link(workspace_id, (label, &path));
        let detail = match first {
            WeekChange::NewAds(new) => format_detail(new),
            _ => None,
        };
        let others = others.iter();
        let others = others.map(|change| build_change_line(self, workspace_id, change));
        let picture = first.find_ad().and_then(|ad| self.find_ad_picture(ad));
        let end = format_week_end(WEEK_END, &needs);
        let page = MailPage::default()
            .add_parts(picture)
            .add_part(MailPart::Title(format_change(first)))
            .add_parts(detail.map(MailPart::Text))
            .add_part(MailPart::Button(button))
            .add_parts(needs)
            .add_parts(others)
            .add_part(MailPart::End(end));
        Some(self.build_mail(&format_subject(first), page))
    }
}

#[cfg(test)]
#[path = "week_mail_tests.rs"]
mod tests;
