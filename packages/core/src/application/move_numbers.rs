use crate::domain::old_account::MoveNumbers;

pub(super) fn format_count(count: i64) -> String {
    let digits = count.to_string();
    let length = digits.len();
    let mut text = String::new();
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (length - place).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

fn join_rows(rows: &[String]) -> String {
    match rows {
        [] => String::new(),
        [one] => one.clone(),
        [first, last] => format!("{first} and {last}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

pub(super) fn format_numbers(numbers: &MoveNumbers) -> String {
    let rows = [
        (numbers.drafts, "draft", "drafts"),
        (numbers.planned_posts, "planned post", "planned posts"),
        (numbers.files, "photo or clip", "photos and clips"),
        (numbers.credits, "credit", "credits"),
    ];
    let rows = rows.into_iter().filter(|(count, ..)| *count > 0);
    let rows = rows.map(|(count, one, many)| {
        let name = if count == 1 { one } else { many };
        format!("{} {name}", format_count(count))
    });
    join_rows(&rows.collect::<Vec<_>>())
}
