use super::*;

#[test]
fn find_language_of_ads() {
    let rows = [
        (
            "Der Kaffee, der dich weckt. Jetzt mit 20 % Rabatt für dich und deine Freunde",
            "de",
        ),
        (
            "Le café qui vous réveille, avec la livraison pour tous",
            "fr",
        ),
        (
            "El café que te despierta, ahora con envío para tu casa",
            "es",
        ),
        (
            "De koffie die je wakker maakt, nu met korting voor het hele jaar",
            "nl",
        ),
        (
            "Il caffè che ti sveglia, ora con spedizione per la tua casa",
            "it",
        ),
        (
            "Kaffet som väcker dig, nu med frakt för hela landet och inte bara i stan",
            "sv",
        ),
        (
            "Kawa, która budzi. Teraz z dostawą do domu i na wynos",
            "pl",
        ),
    ];
    for (text, code) in rows {
        assert_eq!(find_text_language(text), Some(code), "{text}");
    }
}

#[test]
fn reject_text_without_language() {
    for text in [
        "",
        "Harbor Roast",
        "The coffee for your morning, now with 20% off",
        "Café",
    ] {
        assert_eq!(find_text_language(text), None, "{text}");
    }
}
