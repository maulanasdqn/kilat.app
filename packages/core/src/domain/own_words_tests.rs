use super::*;

#[test]
fn find_words_of_titles() {
    let find =
        |titles: &[&str], name: &str| find_own_words(titles.iter().copied(), &[name.to_string()]);
    let brewery = ["Craft Bier Hell", "Craft Bier Dunkel", "Bier Paket"];
    assert_eq!(find(&brewery, "Wine and beer"), ["bier"]);
    let teas = ["Bio Kräutertee", "Kräutertee Abend", "Grüner Tee Sencha"];
    assert_eq!(find(&teas, "Tea"), ["kräutertee", "grüner tee"]);
    assert!(find(&teas, "Beeswax").is_empty());
}

#[test]
fn remove_rare_words() {
    let mut titles = vec!["Pale Bier"; 9];
    titles.push("Wein Geschenk");
    let types = ["Wine and beer".to_string()];
    assert_eq!(find_own_words(titles.into_iter(), &types), ["bier"]);
}
