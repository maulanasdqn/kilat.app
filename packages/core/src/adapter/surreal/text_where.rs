use crate::domain::list_page::ListFilter;

pub fn build_text_where(fields: &[&str], list: &ListFilter) -> String {
    let joined: Vec<String> = fields
        .iter()
        .map(|field| format!("({field} ?? '')"))
        .collect();
    let text = format!("string::lowercase({})", joined.join(" + '\\n' + "));
    let parts: Vec<String> = (0..list.get_search_words().len())
        .map(|index| format!(" AND string::contains({text}, $words[{index}])"))
        .collect();
    parts.concat()
}
