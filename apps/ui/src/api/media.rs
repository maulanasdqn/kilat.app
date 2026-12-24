const MEDIA_PATH: &str = "/api/v1/media/";
const SHOP_PICTURE_HOST: &str = "https://cdn.shopify.com/";
const SMALL_WIDTH: u32 = 640;

pub fn find_image_source(image_key: Option<&str>, image_url: Option<&str>) -> Option<String> {
    match image_key.filter(|key| !key.is_empty()) {
        Some(key) => Some(format!("{MEDIA_PATH}{key}")),
        None => image_url.map(String::from),
    }
}

pub fn build_small_source(source: String) -> String {
    if source.starts_with(MEDIA_PATH) {
        return format!("{source}?size=small");
    }
    if source.starts_with(SHOP_PICTURE_HOST) && !source.contains("width=") {
        let mark = if source.contains('?') { '&' } else { '?' };
        return format!("{source}{mark}width={SMALL_WIDTH}");
    }
    source
}

#[cfg(test)]
#[path = "media_tests.rs"]
mod tests;
