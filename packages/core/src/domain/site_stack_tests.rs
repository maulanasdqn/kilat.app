use super::{build_site_stack, find_extension_handle, format_handle_name, SiteTrace};

fn build_texts(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_string()).collect()
}

#[test]
fn find_extension_handles() {
    let pushowl = "cdn.shopify.com/extensions/01a2a815/pushowl-373-f6413a5/assets/x.js";
    let cart = "cdn.shopify.com/extensions/01a1d5f5/custom-cart-app-us-90/assets/y.js";
    assert_eq!(find_extension_handle(pushowl).as_deref(), Some("pushowl"));
    assert_eq!(
        find_extension_handle(cart).as_deref(),
        Some("custom-cart-app-us")
    );
    assert_eq!(
        find_extension_handle("static.klaviyo.com/onsite/js/a.js"),
        None
    );
}

#[test]
fn format_handle_names() {
    assert_eq!(format_handle_name("custom-cart-app"), "Custom cart app");
}

#[test]
fn build_site_stacks() {
    let trace = SiteTrace {
        script_urls: build_texts(&[
            "static.klaviyo.com/onsite/js/abc",
            "cdn-static.okendo.io/reviews-widget-plus/js/okendo-reviews.js",
            "www.googletagmanager.com/gtag/js",
            "googleads.g.doubleclick.net/pagead/viewthroughconversion/1/",
            "cdn.shopify.com/extensions/01a2/pushowl-373-f64/assets/a.js",
            "cdn.shopify.com/extensions/01a1/custom-cart-app-us-90/assets/b.js",
        ]),
        marks: build_texts(&["fbq("]),
        pixel_keys: build_texts(&["2329312:pixel_id|pixel_type", "99:pixelCode"]),
        social_urls: build_texts(&["https://instagram.com/shop/"]),
        theme: Some(" Dawn ".to_string()),
    };
    let stack = build_site_stack(&trace);
    assert_eq!(stack.theme.as_deref(), Some("Dawn"));
    assert_eq!(
        stack.apps,
        vec!["Custom cart app us", "Klaviyo", "Okendo", "PushOwl"]
    );
    assert_eq!(stack.pixels, vec!["Google Ads", "Meta", "TikTok"]);
    assert_eq!(stack.socials.len(), 1);
}

#[test]
fn build_empty_stack() {
    let stack = build_site_stack(&SiteTrace::default());
    assert!(stack.apps.is_empty() && stack.pixels.is_empty() && stack.theme.is_none());
}
