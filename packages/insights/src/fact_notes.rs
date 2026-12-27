use kilat_core::domain::post_port::PostFacts;

const LIST_NOTE: &str =
    "The list \"facts_of_the_brand\" in \"facts\" has more true facts about this brand. \
When \"product_text\" describes the product, use it first. Then use the first fact of the list. \
Use a different fact of the list only when it helps the same idea. ";
const WAY_NOTE: &str =
    "The field \"way_to_buy\" in \"facts\" says how people buy from this brand. \
Use it as the small step at the end. Write it in the language of the text. ";

pub fn build_fact_notes(facts: &PostFacts) -> String {
    let has_list = !facts.facts_of_the_brand.is_empty();
    let list = has_list.then_some(LIST_NOTE);
    let way = facts.way_to_buy.as_ref().map(|_| WAY_NOTE);
    let notes: Vec<&str> = list.into_iter().chain(way).collect();
    notes.concat()
}

#[cfg(test)]
#[path = "fact_notes_tests.rs"]
mod tests;
