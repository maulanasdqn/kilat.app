use super::LeftOut;

fn find_parts(parts: &[&str], (language, text): (&str, &str)) -> Vec<String> {
    let parts: Vec<String> = parts.iter().map(ToString::to_string).collect();
    LeftOut::build(&parts, language).find_in(text)
}

#[test]
fn find_whole_words_only() {
    let parts = ["joke", "art", "health claims"];
    let text = "No Jokes, only articles about HEALTH claims!";
    assert_eq!(
        find_parts(&parts, ("English", text)),
        ["joke", "health claims"]
    );
    assert!(find_parts(&parts, ("English", "Claims about health")).is_empty());
    assert!(find_parts(&["cheap"], ("English", "The cheapest bag")).is_empty());
}

#[test]
fn find_word_endings() {
    for (language, part, text) in [
        ("German", "billig", "Billige Bohnen"),
        ("de", "billig", "Mit billigen Bohnen"),
        ("German", "Preis", "Kleine Preise"),
        ("German", "kleine Preis", "Unsere kleinen Preisen"),
        ("German", "Vollautomat", "Bohnen f\u{fc}r Vollautomaten"),
        ("German", "billige Bohne", "Keine billigen Bohnen"),
        ("Dutch", "goedkoop", "De goedkoopste bonen"),
        ("French", "gratuit", "Livraison gratuite"),
        ("Spanish", "barato", "Una bolsa barata"),
        ("Italian", "economico", "Una miscela economica"),
    ] {
        assert_eq!(find_parts(&[part], (language, text)), [part], "{text}");
    }
}

#[test]
fn hide_different_words() {
    for (part, text) in [
        ("Preis", "Ein preiswerter Kaffee"),
        ("Art", "Artige Bohnen"),
        ("billig", "Billigkaffee gibt es hier nicht"),
    ] {
        assert!(find_parts(&[part], ("German", text)).is_empty(), "{text}");
    }
}
