use super::*;

const QUOTE: &str = "Breakfast from farms near us";

fn build_request() -> EmailRequest {
    EmailRequest {
        company: "Fern Hotel".to_string(),
        site_text: format!("Welcome to Fern Hotel.\n{QUOTE}!"),
        facts: PostFacts {
            brand: "Northbeam Coffee".to_string(),
            sells: "Fresh coffee beans".to_string(),
            facts_of_the_brand: vec!["Roasted every Monday".to_string()],
            ..PostFacts::default()
        },
        left_out: vec!["cheap".to_string()],
        turn: 1,
        ..EmailRequest::default()
    }
}

fn build_draft(text: &str) -> EmailDraft {
    EmailDraft {
        subject: "Coffee for your breakfast room.".to_string(),
        paragraphs: vec!["Hello,".to_string(), text.to_string()],
        site_quotes: vec![QUOTE.to_string(), "We love our guests".to_string()],
        brand_facts: vec!["Roasted every Monday".to_string(), "Since 1970".to_string()],
    }
}

fn list_problems(text: &str) -> Vec<String> {
    let request = build_request();
    request.list_problems(&build_draft(text).build_true(&request))
}

#[test]
fn show_only_true_reasons() {
    let draft = build_draft("Can we meet?").build_true(&build_request());
    let reasons = draft.list_reasons(Some("fern.example"));
    let texts: Vec<&str> = reasons.iter().map(|reason| reason.text.as_str()).collect();
    assert_eq!(texts, [QUOTE, "Roasted every Monday"]);
    assert_eq!(reasons[0].link.as_deref(), Some("https://fern.example"));
    assert_eq!(reasons[1].link, None);
    assert_eq!(
        draft.build_words().subject,
        "Coffee for your breakfast room"
    );
}

#[test]
fn accept_short_email() {
    let text = "Your breakfast comes from farms near you. Can I bring two bags?";
    assert_eq!(list_problems(text), Vec::<String>::new());
}

#[test]
fn find_bad_words() {
    let long = format!("{} Can we meet?", "coffee ".repeat(80));
    let texts = [
        (long.as_str(), "Write 80 at most"),
        ("We roast coffee.", "one question"),
        ("Can we meet? Or call?", "one question"),
        ("See www.north.example. Can we meet?", "a link"),
        ("Our cheap beans are good. Can we meet?", "cheap"),
        ("We have 4500 happy buyers. Can we meet?", "4500"),
    ];
    for (text, part) in texts {
        let problems = list_problems(text);
        assert!(
            problems.iter().any(|line| line.contains(part)),
            "{part} {problems:?}"
        );
    }
}

#[test]
fn write_shorter_next_email() {
    let mut request = build_request();
    let last = |count: usize| EmailWords {
        text: "word ".repeat(count),
        ..EmailWords::default()
    };
    request.last_email = Some(last(30));
    assert_eq!(request.get_longest(), 29);
    request.last_email = Some(last(78));
    assert_eq!(request.get_longest(), 50);
}

#[test]
fn read_whole_address() {
    let address = read_postal_address(" 14 Harbor Street,\nPortland, OR 97201. ").unwrap();
    assert_eq!(address, "14 Harbor Street, Portland, OR 97201");
    assert!(read_postal_address("Portland, Oregon").is_err());
    assert!(read_postal_address("14 A").is_err());
}

#[test]
fn show_offer_in_end() {
    let address = "14 Harbor Street, Portland, OR 97201";
    let end = build_email_end("Northbeam Coffee", address);
    let start = "This is an offer from Northbeam Coffee, 14 Harbor Street";
    assert!(end.starts_with(start), "{end}");
    assert!(end.ends_with("Reply \"no\" and we do not write again"));
    let end = build_email_end(" ", address);
    assert!(end.starts_with("This is an offer. Our address is 14 Harbor"));
}
