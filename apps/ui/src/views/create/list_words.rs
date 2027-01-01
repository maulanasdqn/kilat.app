use crate::api::post_list_types::PostCounts;
use crate::api::post_list_types::PostGroup;
use crate::api::post_list_types::PostRow;
use crate::api::post_list_types::TopResult;
use crate::views::create::post_words::format_post_state;
use crate::views::dates::format_date;
use crate::views::dates::format_month;
use crate::views::format::format_noun_count;
use crate::views::paged_list::encode_query_value;
use crate::views::publish::join_places;

const CHUNK: i64 = 20;

pub fn build_group_path((view, search): (&str, &str), page: i64) -> String {
    let mut parts = vec![format!("max={}", page * CHUNK)];
    if let Some(group) = PostGroup::find(view) {
        parts.push(format!("group={}", group.get_key()));
    }
    let search = search.trim();
    if !search.is_empty() {
        parts.push(format!("q={}", encode_query_value(search)));
    }
    format!("/posts/groups?{}", parts.join("&"))
}

pub fn format_row_line(row: &PostRow, group: PostGroup) -> String {
    let last = row
        .went_out
        .as_ref()
        .filter(|_| group == PostGroup::WentOut);
    let day = last.and_then(|last| format_date(&last.at));
    match (last, day) {
        (Some(last), Some(day)) if !last.places.is_empty() => {
            format!("{day}, {}", join_places(&last.places))
        }
        (_, Some(day)) => day,
        _ => format_post_state(&row.post),
    }
}

pub fn format_top_line(top: &TopResult) -> String {
    let views = format_noun_count(top.views, "view");
    format!("{}, {views}", top.place.get_name())
}

pub fn build_months(rows: Vec<PostRow>, group: PostGroup) -> Vec<(String, Vec<PostRow>)> {
    let mut months: Vec<(String, Vec<PostRow>)> = Vec::new();
    for row in rows {
        let last = row
            .went_out
            .as_ref()
            .filter(|_| group == PostGroup::WentOut);
        let name = last.and_then(|last| format_month(&last.at));
        let name = name.unwrap_or_default();
        match months.last_mut() {
            Some((month, rows)) if *month == name => rows.push(row),
            _ => months.push((name, vec![row])),
        }
    }
    months
}

pub fn list_other_groups(counts: PostCounts, group: PostGroup) -> Vec<(PostGroup, String)> {
    let others = PostGroup::TABS.into_iter().filter(|other| *other != group);
    let rows = others.map(|other| (other, counts.count_group(other)));
    let found = rows.filter(|(_, count)| *count > 0);
    let format_row = |(other, count): (PostGroup, i64)| {
        let posts = if count == 1 { "post" } else { "posts" };
        (other, format!("{count} {posts} in {}", other.get_name()))
    };
    found.map(format_row).collect()
}

pub fn format_empty_group(group: PostGroup, has_search: bool) -> &'static str {
    match (has_search, group) {
        (true, _) => "No post here has these words",
        (_, PostGroup::Planned) => "No post has a plan now",
        (_, PostGroup::WentOut) => "No post went out yet",
        _ => "No post waits for a plan",
    }
}

#[cfg(test)]
#[path = "list_words_tests.rs"]
mod tests;
