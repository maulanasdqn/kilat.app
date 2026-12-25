use super::*;

const ROOM: Room = Room {
    width: 912,
    height: 499,
    size: 100,
};

#[test]
fn build_lines_of_words() {
    let block = WordBlock::build("Your coffee is roasted this Monday", ROOM);
    assert_eq!(block.lines, ["Your coffee is", "roasted this", "Monday"]);
    assert_eq!((block.size, block.find_height()), (100, 363));
    let block = WordBlock::build("Try one bag today", ROOM);
    assert_eq!(block.lines, ["Try one bag today"]);
}

#[test]
fn use_small_letters() {
    let long = "We roast each bag on Monday. ".repeat(6);
    let block = WordBlock::build(&long, ROOM);
    assert!(block.size < 76 && block.find_height() <= ROOM.height);
    let word = WordBlock::build("Rindfleischetikettierung", ROOM);
    assert_eq!(word.lines.len(), 1);
    assert!(word.size < 76);
}

#[test]
fn split_words_without_spaces() {
    let block = WordBlock::build(&"\u{65b0}".repeat(20), ROOM);
    assert_eq!(block.lines.len(), 3);
    assert!(block.lines.iter().all(|line| !line.contains(' ')));
}

#[test]
fn find_direction_of_words() {
    assert!(is_right_to_left("\u{0642}\u{0647}\u{0648}\u{0629} Fresh"));
    assert!(!is_right_to_left("Fresh \u{0642}"));
    assert!(!is_right_to_left("20%"));
}

#[test]
fn join_number_and_unit() {
    let block = WordBlock::build("Each bag of beans has 340 g. Buy 2 now", ROOM);
    let lines = block.lines;
    assert!(
        lines.iter().any(|line| line.contains("340 g.")),
        "{lines:?}"
    );
    assert!(lines.iter().all(|line| !line.starts_with('g')));
    assert_eq!(
        list_words("20 % less, 2 bags"),
        ["20 %", "less,", "2", "bags"]
    );
}
