use crate::api::blog_calls::BlogSite;
use crate::api::plan_types::PostPlace;
use crate::api::post_types::Allowance;
use crate::api::post_types::Post;
use crate::api::yes_calls::YesStep;
use crate::views::carousel::find_work_stop;
use crate::views::carousel::CardStop;
use crate::views::format::format_noun_count;

pub const CARDS: &str = "4 to 6 pictures in a new draft";
pub const SAME: &str = "The same post";
pub const NEW_TITLE: &str = "Make something new from this idea";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MoreChoice {
    pub places: Vec<PostPlace>,
    pub has_carousel: bool,
    pub has_article: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkRow {
    pub is_open: bool,
    pub price: i64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkRows {
    pub carousel: WorkRow,
    pub article: WorkRow,
    pub has_prices: bool,
    pub left: i64,
    pub must_pay: bool,
    pub can_pay: bool,
}

pub fn list_more_places(post: &Post, has_blog: bool) -> Vec<PostPlace> {
    let planned = post.plan.iter().flat_map(|plan| plan.places.clone());
    let posted = post.round.iter().map(|turn| turn.place);
    let used: Vec<PostPlace> = planned.chain(posted).collect();
    let places = PostPlace::list_open(has_blog, &[]).into_iter();
    places.filter(|place| !used.contains(place)).collect()
}

pub fn can_have_copy(post: &Post) -> bool {
    let is_simple = post.find_carousel().is_none() && !post.is_article();
    post.moved.is_none() && post.claims.is_empty() && is_simple
}

pub fn has_more_places(post: &Post) -> bool {
    let has_places = !list_more_places(post, false).is_empty();
    !post.is_article() && (can_have_copy(post) || has_places)
}

pub fn find_copy_label(copy: &Post) -> &'static str {
    if copy.is_article() {
        "Open the article of this idea"
    } else if copy.find_carousel().is_some() {
        "Open the carousel of this idea"
    } else {
        "Open the new draft of this idea"
    }
}

pub fn find_work_rows(post: &Post, (allowance, is_owner): (Option<&Allowance>, bool)) -> WorkRows {
    let credits = allowance.and_then(|allowance| allowance.credits.as_ref());
    let find_stop = |price| credits.and_then(|credits| find_work_stop(credits, (price, is_owner)));
    let stop = find_stop(0);
    let is_open = post.moved.is_none() && post.claims.is_empty() && stop != Some(CardStop::Email);
    let has_articles = allowance.is_some_and(|allowance| allowance.has_articles);
    WorkRows {
        carousel: WorkRow {
            is_open: is_open && can_have_copy(post),
            price: credits.map_or(0, |credits| credits.carousel),
        },
        article: WorkRow {
            is_open: is_open && has_articles && !post.is_article(),
            price: credits.map_or(0, |credits| credits.article),
        },
        has_prices: credits.is_some(),
        left: credits.map_or(0, |credits| credits.left),
        must_pay: stop == Some(CardStop::Credits),
        can_pay: find_stop(i64::MAX).is_some(),
    }
}

impl WorkRows {
    pub fn has_open(&self) -> bool {
        self.carousel.is_open || self.article.is_open
    }

    pub fn find_price(&self, price: i64) -> Option<i64> {
        self.has_prices.then_some(price)
    }
}

impl MoreChoice {
    pub fn build_first(open: &[PostPlace], last: &[PostPlace]) -> Self {
        let mut places = open.to_vec();
        places.retain(|place| last.contains(place));
        Self {
            places,
            ..Self::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.places.is_empty() && !self.has_work()
    }

    fn has_work(&self) -> bool {
        self.has_carousel || self.has_article
    }

    fn count_credits(&self, rows: WorkRows) -> i64 {
        let works = [
            (self.has_carousel, rows.carousel),
            (self.has_article, rows.article),
        ];
        let chosen = works.into_iter().filter(|(has_work, _)| *has_work);
        chosen.map(|(_, row)| row.price).sum()
    }

    pub fn has_stop(&self, rows: WorkRows) -> bool {
        let is_short = rows.can_pay && self.count_credits(rows) > rows.left;
        self.has_work() && (rows.must_pay || is_short)
    }

    fn format_places(&self) -> Option<String> {
        let count = i64::try_from(self.places.len()).unwrap_or(0);
        (count > 0).then(|| format_noun_count(count, "place"))
    }

    pub fn format_label(&self, rows: WorkRows) -> String {
        if self.has_stop(rows) {
            return "Get more credits".to_string();
        }
        let work = match (self.has_carousel, self.has_article) {
            (false, false) => None,
            (true, false) => Some("Make a carousel"),
            (false, true) => Some("Write the article"),
            (true, true) => Some("Make both"),
        };
        match (self.format_places(), work) {
            (None, None) => "Choose a place".to_string(),
            (None, Some(work)) => work.to_string(),
            (Some(places), None) => format!("Add {places}"),
            (Some(places), Some(work)) => format!("{work} and add {places}"),
        }
    }

    pub fn format_sum(&self, rows: WorkRows) -> Option<String> {
        let carousel = self.has_carousel.then(|| "1 carousel".to_string());
        let article = self.has_article.then(|| "1 article".to_string());
        let parts = [self.format_places(), carousel, article];
        let parts: Vec<String> = parts.into_iter().flatten().collect();
        let (last, others) = parts.split_last()?;
        let sum = format_noun_count(self.count_credits(rows), "credit");
        let names = if others.is_empty() {
            last.clone()
        } else {
            format!("{} and {last}", others.join(", "))
        };
        rows.has_prices.then(|| format!("{names}, {sum} more"))
    }
}

pub fn format_article_row(site: &BlogSite, price: Option<i64>) -> String {
    match site.name.as_ref().filter(|_| site.can_post()) {
        Some(name) => {
            let text = format_row(&format!("A page for {name}"), price);
            format!("{text}. It goes out by itself")
        }
        None => format_row("A page for your website", price),
    }
}

pub fn format_row(text: &str, price: Option<i64>) -> String {
    let price = price.map(|price| format_noun_count(price, "credit").replace(' ', "\u{a0}"));
    price.map_or_else(|| text.to_string(), |price| format!("{text}, {price}"))
}

pub fn format_new_yes(post: &Post, (must_get_yes, is_owner): (bool, bool)) -> Option<String> {
    let has_yes = match post.yes_step {
        YesStep::Given => true,
        YesStep::Free => !is_owner,
        YesStep::Waits | YesStep::Change => false,
    };
    let line = match post.find_guest() {
        Some(guest) => format!("{guest} must say yes again, because the post goes to a new place"),
        None => "This post needs a new yes, because it goes to a new place".to_string(),
    };
    (must_get_yes && has_yes).then_some(line)
}

pub fn format_left(rows: WorkRows) -> Option<String> {
    let left = format_noun_count(rows.left, "credit");
    rows.has_prices.then(|| format!("You have {left}"))
}

#[cfg(test)]
#[path = "more_words_tests.rs"]
mod tests;
