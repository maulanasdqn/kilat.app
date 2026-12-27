use super::list_social_links;

fn build_urls(urls: &[&str]) -> Vec<String> {
    urls.iter().map(|url| (*url).to_string()).collect()
}

#[test]
fn list_one_link_each() {
    let urls = build_urls(&[
        "https://instagram.com/tentree/",
        "https://www.instagram.com/other/",
        "https://www.facebook.com/sharer/sharer.php?u=x",
        "https://facebook.com/tentree/",
        "https://youtube.com/@tentree",
        "https://example.com/instagram.com",
        "javascript:void(0)",
    ]);
    let links = list_social_links(&urls);
    let networks: Vec<&str> = links.iter().map(|link| link.network.as_str()).collect();
    assert_eq!(networks, vec!["Instagram", "Facebook", "YouTube"]);
    assert_eq!(links[0].url, "https://instagram.com/tentree/");
}

#[test]
fn read_twitter_as_x() {
    let urls = build_urls(&["https://twitter.com/shop", "https://x.com/shop"]);
    assert_eq!(list_social_links(&urls).len(), 1);
}
