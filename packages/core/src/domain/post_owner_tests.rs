use super::*;

fn build_facts() -> PostFacts {
    PostFacts {
        brand: "Northbeam".to_string(),
        product: "House Blend 250 g".to_string(),
        price: Some("$14.00".to_string()),
        ..PostFacts::default()
    }
}

#[test]
fn find_promise_without_source() {
    for text in [
        "It heals your back.",
        "Hilft gegen Schmerzen",
        "Das ist gut für die Gesundheit",
        "Bon pour la santé",
        "You can make money with it",
    ] {
        assert!(has_promise(text, "House Blend"), "{text}");
    }
    for text in ["We roast on Monday", "Paint your cup", "Fatto con cura"] {
        assert!(!has_promise(text, "House Blend"), "{text}");
    }
    assert!(!has_promise("A healthy snack", "Healthy bars"));
}

#[test]
fn find_promise_with_pair() {
    for text in [
        "Lose 5 kg in two weeks",
        "Doubles your income in a month",
        "Grow your sales by 30%",
        "Reduces wrinkles by 40%",
        "Helps you sleep better",
        "Prevents colds",
        "Detox your body",
        "Kills 99% of germs",
        "Safe for pregnant women",
        "Hilft gegen Rückenschmerzen",
        "Verdoppelt dein Einkommen",
        "Lindert Stress",
        "Réduit les rides",
        "Aiuta a dormire",
        "Duplica tus ingresos",
        "Helpt je beter slapen",
    ] {
        assert!(has_promise(text, "Soy candles"), "{text}");
        assert!(!has_promise(text, text), "{text}");
    }
    assert!(has_promise("Lose 5 kg", "Never lose your keys"));
}

#[test]
fn accept_plain_facts() {
    for text in [
        "Free delivery over $50",
        "Made in Ohio",
        "You can return it for 30 days",
        "Our sales team helps you choose",
        "Each bag holds 2 kg",
        "Less plastic in each box",
        "Safe for the dishwasher",
        "Grow your own basil",
        "Stress-free returns",
        "Burns for 40 hours",
        "Our summer sales start on Friday",
        "Weniger Verpackung, mehr Kaffee",
        "Plus de 30 couleurs",
    ] {
        assert!(!has_promise(text, "Soy candles"), "{text}");
    }
}

#[test]
fn find_fact_without_source() {
    for text in [
        "Our organic beans",
        "Made in Portland",
        "Free shipping today",
        "Aus biologischem Anbau",
        "Livraison gratuite",
    ] {
        assert!(has_open_fact(text, "House Blend"), "{text}");
        assert!(!has_promise(text, "House Blend"), "{text}");
        assert!(is_open_sentence(text, &build_facts()), "{text}");
    }
    assert!(!has_open_fact("Our organic beans", "Organic house blend"));
    let written = build_claim("Free shipping today.", ("", ""), &build_facts());
    assert!(!written.is_own && !written.needs_link);
}

#[test]
fn accept_words_of_owner() {
    let facts = build_facts();
    let owner = "Say that shipping is free from $30";
    let build = |text: &str| build_claim(text, ("", owner), &facts);
    assert!(build("Free shipping from $30.").can_accept());
    assert!(build("Shipping is on us.").can_accept());
    assert!(!build("Free shipping from $20.").is_own);
    assert!(!build("Most bags do not say it.").is_own);
}

#[test]
fn reject_words_of_writer() {
    let facts = build_facts();
    let owner = "Our decaf is back, freshly roasted on Friday";
    let written = "Most bags do not tell you when they were roasted";
    let build = |text: &str| build_claim(text, ("", owner), &facts);
    assert!(!build(written).is_own && !build(written).can_accept());
    assert!(build("Our decaf is back, freshly roasted on Friday").is_own);
}

#[test]
fn reject_promise_without_link() {
    let facts = build_facts();
    let own = build_own_claim("It cures headaches.", &facts);
    assert!(own.is_own && own.needs_link && !own.can_accept());
    let written = build_claim("It is good for your health.", ("", ""), &facts);
    assert!(written.needs_link && !written.is_own);
}
