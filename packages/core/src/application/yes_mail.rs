use chrono::{DateTime, Utc};

use super::post_mail::Letter;
use crate::domain::mail_page::{MailLink, MailPage, MailPart, MailRow};
use crate::domain::mail_port::Mail;
use crate::domain::media::PictureSize;
use crate::domain::post::Post;
use crate::domain::post_calendar::join_place_names;
use crate::domain::post_plan::{format_on_day, PostPlan};
use crate::domain::post_yes::YesStep;

const MAX_ROWS: usize = 10;
const YES_LABEL: &str = "Say yes or ask for a change";
const YES_FIRST: &str = "No post goes out before you say yes";
const GUEST_LINE: &str = "You need no account";
const YES_END: &str = "You get this email because you say yes before a post goes out. \
    You can change that on the page Your team";
const ANSWER_END: &str = "You get this email because you asked for a yes";
const LOST_END: &str =
    "You get this email because the person who asked for a yes is not in the team now";

pub struct YesAsk<'a> {
    pub posts: &'a [Post],
    pub maker: Option<&'a str>,
    pub is_change: bool,
    pub is_second: bool,
    pub link: &'a str,
    pub sender: Option<&'a str>,
}

pub struct YesAnswer<'a> {
    pub posts: &'a [Post],
    pub reader: &'a str,
    pub step: YesStep,
    pub has_lost_maker: bool,
}

fn format_place_time(plan: &PostPlan, now: DateTime<Utc>) -> String {
    let (places, day) = (join_place_names(&plan.places), plan.build_local(now).day);
    format!("{places}, {day} {}", plan.format_clock())
}

pub(super) fn format_plan(post: &Post, now: DateTime<Utc>) -> String {
    let plan = post.plan.as_ref();
    plan.map(|plan| format_place_time(plan, now))
        .unwrap_or_default()
}

fn format_wish(post: &Post) -> Option<String> {
    let yes = post.plan.as_ref()?.yes.as_ref()?;
    Some(format!("“{}”", yes.wish.as_ref()?.text))
}

fn format_ask_title(ask: &YesAsk, now: DateTime<Utc>) -> String {
    let plan = ask.posts.first().and_then(|post| post.plan.as_ref());
    let day = plan.map(|plan| format_on_day(&plan.build_local(now).day));
    match (ask.posts.len(), ask.is_second) {
        (1, false) => format!("can this post go out {}?", day.unwrap_or_default()),
        (1, true) => "this post still waits for your yes".to_string(),
        (count, false) => format!("can these {count} posts go out?"),
        (count, true) => format!("{count} posts still wait for your yes"),
    }
}

fn format_answer_title(answer: &YesAnswer) -> String {
    let (reader, count) = (answer.reader, answer.posts.len());
    match (answer.step, count) {
        (YesStep::Change, 1) => format!("{reader} asks for a change"),
        (YesStep::Change, _) => format!("{reader} asks for changes in {count} posts"),
        (_, 1) if answer.has_lost_maker => format!("{reader} said yes to a post"),
        (_, 1) => format!("{reader} said yes to your post"),
        (_, _) => format!("{reader} said yes to {count} posts"),
    }
}

fn format_first_letter(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(char::to_uppercase);
    first.into_iter().flatten().chain(letters).collect()
}

fn add_rows(page: MailPage, rows: Vec<MailRow>) -> MailPage {
    let mut rows = rows.into_iter();
    let first = rows.next().map(MailPart::FirstRow);
    page.add_parts(first).add_parts(rows.map(MailPart::Row))
}

impl Letter {
    pub(super) fn build_yes_row(&self, post: &Post, (text, action): (String, MailLink)) -> MailRow {
        MailRow {
            picture: self.find_picture(post, PictureSize::Square),
            title: post.format_short_title(),
            text,
            action,
        }
    }

    fn list_ask_parts(&self, ask: &YesAsk, now: DateTime<Utc>) -> Vec<MailPart> {
        let [post] = ask.posts else {
            return Vec::new();
        };
        let plan = format_plan(post, now);
        let action = if ask.is_change { "changed" } else { "made" };
        let made = ask.maker.map(|maker| format!("{maker} {action} it for "));
        let picture = self.find_picture(post, PictureSize::Small);
        let words = MailPart::Section {
            title: post.words.first_line.clone(),
            text: post.words.text.clone(),
        };
        let mut parts = vec![MailPart::Text(made.unwrap_or_default() + &plan)];
        parts.extend(picture.map(MailPart::Picture));
        parts.push(words);
        parts
    }

    fn list_ask_ends(&self, ask: &YesAsk) -> [MailPart; 2] {
        let Some(sender) = ask.sender else {
            let texts = (YES_FIRST.to_string(), YES_END.to_string());
            return [MailPart::Text(texts.0), MailPart::End(texts.1)];
        };
        let brand = &self.brand;
        let end = format!("{sender} asked you to say yes to the posts of {brand}");
        let text = format!("{GUEST_LINE}. {YES_FIRST}");
        [MailPart::Text(text), MailPart::End(end)]
    }

    pub fn build_ask_mail(&self, ask: &YesAsk, now: DateTime<Utc>) -> Mail {
        let title = format_ask_title(ask, now);
        let shown = if ask.posts.len() == 1 { 0 } else { MAX_ROWS };
        let rows = ask.posts.iter().take(shown).map(|post| {
            let link = format!("{}&post={}", ask.link, post.id);
            let action = MailLink::new("Read the post", &link);
            self.build_yes_row(post, (format_plan(post, now), action))
        });
        let page = MailPage::default()
            .add_part(MailPart::Title(format_first_letter(&title)))
            .add_parts(self.list_ask_parts(ask, now));
        let page = add_rows(page, rows.collect())
            .add_part(MailPart::Button(MailLink::new(YES_LABEL, ask.link)))
            .add_parts(self.list_ask_ends(ask));
        self.build_mail(&title, page)
    }

    pub fn build_answer_mail(&self, answer: &YesAnswer, now: DateTime<Utc>) -> Mail {
        let title = format_answer_title(answer);
        let is_change = answer.step == YesStep::Change;
        let rows = answer.posts.iter().take(MAX_ROWS).map(|post| {
            let wish = format_wish(post).filter(|_| is_change);
            let (path, label) = if is_change {
                ("create/posts", "Open the post")
            } else {
                ("publish", "See the post")
            };
            let link = format!("{}/{path}/{}", self.site_url, post.id);
            let text = wish.unwrap_or_else(|| format_plan(post, now));
            self.build_yes_row(post, (text, MailLink::new(label, link)))
        });
        let page = MailPage::default().add_part(MailPart::Title(title.clone()));
        let page = add_rows(page, rows.collect());
        let end = if answer.has_lost_maker {
            LOST_END
        } else {
            ANSWER_END
        };
        let page = page.add_part(MailPart::End(end.to_string()));
        self.build_mail(&title, page)
    }
}

#[cfg(test)]
#[path = "yes_mail_tests.rs"]
mod tests;
