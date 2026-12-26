use crate::api::work_calls::WorkSize;

const MEGABYTE: i64 = 1024 * 1024;

pub fn list_work_rows(size: &WorkSize) -> Vec<(&'static str, i64)> {
    let rows = [
        ("Posts, with the words", size.posts),
        ("Pictures", size.pictures),
        ("Videos", size.videos),
    ];
    rows.into_iter().filter(|(_, count)| *count > 0).collect()
}

pub fn format_work_line(brand: &str) -> String {
    let brand = brand.trim();
    if brand.is_empty() {
        return "Get all your posts in one file, with a folder for each post".to_string();
    }
    format!("Get all posts of {brand} in one file, with a folder for each post")
}

pub fn format_size_line(bytes: i64) -> String {
    let size = match bytes / MEGABYTE {
        0 => "Less than 1 MB".to_string(),
        count => format!("About {count} MB"),
    };
    format!("{size}. It opens on each computer")
}

#[cfg(test)]
#[path = "work_words_tests.rs"]
mod tests;
