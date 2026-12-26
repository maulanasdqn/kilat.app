use crate::domain::mail_page::{MailPage, MailPart};
use crate::domain::mail_port::Mail;

const POST_PATH: &str = "/create/posts/";
const MAX_SUBJECT: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpPost {
    pub id: String,
    pub title: String,
    pub problem: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HelpNote {
    pub text: String,
    pub email: String,
    pub brand: String,
    pub device: Option<String>,
    pub page: Option<String>,
    pub post: Option<HelpPost>,
}

fn build_subject(text: &str) -> String {
    let line = text.lines().next().unwrap_or_default();
    let short: String = line.chars().take(MAX_SUBJECT).collect();
    format!("Help: {}", short.trim())
}

impl HelpNote {
    fn list_facts(&self) -> Vec<String> {
        let mut facts = vec![format!("From: {}", self.email)];
        if !self.brand.is_empty() {
            facts.push(format!("Brand: {}", self.brand));
        }
        if let Some(post) = &self.post {
            facts.push(format!("Post: {}, {POST_PATH}{}", post.title, post.id));
            let problem = post.problem.as_ref();
            facts.extend(problem.map(|problem| format!("Its last message: {problem}")));
        }
        facts.extend(self.page.iter().map(|page| format!("Page: {page}")));
        facts.extend(self.device.iter().map(|device| format!("Device: {device}")));
        facts
    }

    pub fn build_mail(&self, support: &str) -> Mail {
        let lines = self.text.lines().map(str::trim);
        let lines = lines.filter(|line| !line.is_empty());
        let subject = build_subject(&self.text);
        let page = MailPage::default()
            .add_parts(lines.map(|line| MailPart::Text(line.to_string())))
            .add_parts(self.list_facts().into_iter().map(MailPart::Note));
        Mail {
            reply_to: Some(self.email.clone()),
            ..page.build_mail(support, &subject)
        }
    }
}

#[cfg(test)]
#[path = "help_mail_tests.rs"]
mod tests;
