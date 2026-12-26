const MAX_WIDER: usize = 3;
const MAX_WORDS: usize = 6;
const SHORTEST_PART: usize = 3;
const COMMON_WORDS: &str = "a about all am an and any are as at be but by can could did do does \
for from get had has have how i if in into is it its just make many me more much my need no not \
of off on one or our out should so some than that the their them then there they this to too up \
us use very want was we were what when where which who whom whose why will with work works would \
you your \
aber als am auf aus bei bin bist das dass dem den der des die ein eine einen einer es f\u{fc}r \
geht hat ich ihr im ist ja kann man mein mit nach nicht oder sein sich sie sind um und uns von \
wann warum was welche wenn wer wie wir wird wo zu zum zur \
aan bij dat de deze dit een en er hebben het hoe ik je kan maar met mijn naar niet om ook op te \
van voor waar waarom wat welke wie wij zijn \
au aux avec ce ces comment dans des du elle en est et faire il ils je la le les leur mais mes mon \
ne nous on ou o\u{f9} par pas peut plus pour pourquoi quand que quel quelle qui sa se ses son sur un \
une vos votre vous \
al c\u{f3}mo con cu\u{e1}l cu\u{e1}ndo del d\u{f3}nde el ella es esta este hay la las lo los mi muy no o \
para pero por porque puede que qu\u{e9} se si sin son su sus un una y yo \
che chi come cosa da dal dei della di dove e gli ho il io ma mia mio nel non per perch\u{e9} pi\u{f9} \
quale quando quanto questo se si sono su tra uno";

pub fn build_wider_words(word: &str) -> Vec<String> {
    let parts: Vec<&str> = word.split_whitespace().collect();
    let count = parts.len();
    let mut wider: Vec<String> = Vec::new();
    for start in 1..count {
        wider.push(parts[start..].join(" "));
    }
    if count > 2 {
        wider.insert(1, parts[..count - 1].join(" "));
    }
    wider.truncate(MAX_WIDER);
    wider
}

fn is_common_part(part: &str) -> bool {
    part.split_whitespace().all(|word| {
        let word = word.trim_matches(|letter: char| !letter.is_alphanumeric());
        let word = word.to_lowercase();
        word.is_empty() || COMMON_WORDS.split_whitespace().any(|known| known == word)
    })
}

pub fn list_search_parts(search: &str) -> Vec<String> {
    let words: Vec<&str> = search.split_whitespace().take(MAX_WORDS).collect();
    let mut parts = Vec::new();
    for size in (1..words.len()).rev() {
        let found = words.windows(size).map(|part| part.join(" "));
        parts.extend(
            found.filter(|part| part.chars().count() >= SHORTEST_PART && !is_common_part(part)),
        );
    }
    parts
}

#[cfg(test)]
#[path = "wider_words_tests.rs"]
mod tests;
