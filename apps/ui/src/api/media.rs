const MEDIA_PATH: &str = "/api/v1/media/";

pub fn find_image_source(image_key: Option<&str>, image_url: Option<&str>) -> Option<String> {
    match image_key.filter(|key| !key.is_empty()) {
        Some(key) => Some(format!("{MEDIA_PATH}{key}")),
        None => image_url.map(String::from),
    }
}

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
