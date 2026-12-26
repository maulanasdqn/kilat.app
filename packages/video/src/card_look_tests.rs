use super::*;
use crate::card_lines::get_room_width;

const GREEN: Paint = Paint([13, 59, 50]);
const YELLOW: Paint = Paint([232, 176, 74]);
const TEXTS: [&str; 6] = [
    "Your grinder matters more than your beans, so look at it now",
    "Kaffeebohnenqualitätsprüfung Röstgradunterschiede Mahlgrad!!",
    "Votre café a six mois ? Regardez la date avant de l’acheter.",
    "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
    "Donaudampfschifffahrtselektrizitätenhauptbetriebswerkbauunte",
    "Fresh",
];

fn build_face<'a>(large: &'a str, small: &'a str, part: CardPart) -> CardFace<'a> {
    CardFace {
        large,
        small,
        brand: "Northbeam Coffee",
        part,
        back: GREEN,
        accents: &[GREEN, YELLOW],
        has_photo: false,
    }
}

#[test]
fn show_each_word_inside() {
    let letters = CardLetters::load().expect("The fonts are not valid.");
    let small = "Kleine Stücke schmecken bitter und große Stücke schmecken sauer, darum sieb sie zuerst ab.";
    assert_eq!(small.chars().count(), 90);
    for large in TEXTS {
        for part in [CardPart::First, CardPart::Middle, CardPart::Last] {
            let blocks = letters.build_blocks(&build_face(large, small, part));
            let mut end = 0.0;
            for block in &blocks {
                assert!(block.top >= end, "{large}");
                end = block.top + block.measure_height();
                let widths = block.lines.iter().map(|(_, width)| *width);
                assert!(
                    widths.fold(0.0, f32::max) <= get_room_width() + 1.0,
                    "{large}"
                );
            }
            assert!(end <= f32::from(CARD_HEIGHT) - SIDE + 1.0, "{large}");
            let words: Vec<String> = blocks
                .iter()
                .flat_map(|block| block.lines.iter().map(|(line, _)| line.replace(' ', "")))
                .collect();
            assert!(words.concat().contains(&large.replace(' ', "")), "{large}");
        }
    }
}

#[test]
fn use_readable_paint() {
    let letters = CardLetters::load().expect("The fonts are not valid.");
    for back in [GREEN, YELLOW, Paint([245, 239, 228]), Paint([120; 3])] {
        let face = CardFace {
            back,
            ..build_face("Fresh beans", "Swipe", CardPart::First)
        };
        let blocks = letters.build_blocks(&face);
        assert_eq!(blocks.len(), 3);
        for block in blocks {
            assert!(block.paint.find_contrast(back) >= 4.5);
        }
    }
    let blocks = letters.build_blocks(&build_face("Fresh beans", "", CardPart::First));
    assert_eq!(blocks[0].paint, YELLOW);
    assert_eq!(blocks[0].lines[0].0, "Northbeam Coffee");
    let blocks = letters.build_blocks(&build_face("Fresh beans", "", CardPart::Middle));
    assert_eq!(blocks.len(), 1);
}

#[test]
fn find_missing_letters() {
    let letters = CardLetters::load().expect("The fonts are not valid.");
    for text in TEXTS {
        assert!(letters.has_letters(text), "{text}");
    }
    assert!(letters.has_letters("Świeża kawa, свежий кофе, φρέσκος καφές, 250 g – 14 €"));
    assert!(!letters.has_letters("Party \u{1F389}"));
    assert!(!letters.has_letters("قهوة"));
}
