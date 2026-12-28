use kilat_core::domain::email_words::{EmailDraft, EmailRequest};

pub const QUOTE: &str = "Breakfast from farms near us";

pub fn build_draft(request: &EmailRequest) -> EmailDraft {
    let has_quote = request.site_text.contains(QUOTE);
    let start = if has_quote {
        "Your website says that breakfast comes from farms near you."
    } else {
        "We roast coffee for small places."
    };
    let paragraphs = [
        "Hello,",
        start,
        "Can I bring two bags for your team?",
        &request.facts.brand,
    ];
    EmailDraft {
        subject: "Coffee for your breakfast room.".to_string(),
        paragraphs: paragraphs.map(str::to_string).to_vec(),
        site_quotes: if has_quote {
            vec![QUOTE.to_string(), "We love every guest".to_string()]
        } else {
            Vec::new()
        },
        brand_facts: Vec::new(),
    }
}
