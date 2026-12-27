use crate::domain::ad_list::{AdFilter, AdMedia};
use crate::domain::list_page::ListFilter;

pub const SHOP_LINK: &str = "(SELECT VALUE <string>record::id(id) FROM shops \
    WHERE tenant_id = $tenant_id AND string::replace(domain, 'www.', '') = $parent.landing_domain \
    LIMIT 1)[0] AS shop_id";
pub const PRODUCT_KEYS: &str = "SELECT VALUE version_key FROM ads WHERE tenant_id = $tenant_id \
    AND $product AND landing_domain = $product.domain AND string::ends_with( \
        string::replace(string::split(string::split(string::lowercase(landing_url) + '?', '?')[0] \
            + '#', '#')[0] + '|', '/|', '|'), $product.path + '|')";
pub const AD_FACTS: &str =
    "{ countries: countries, version_count: version_count, live_count: live_count, \
    last_seen_at: last_seen_at, days_since_seen: duration::days(time::now() - last_seen_at), \
    days_running: IF started_at THEN run_days END, \
    days_since_found: duration::days(time::now() - found_at), \
    is_stopped: checked_at != NONE AND last_seen_at + 3d < checked_at }";
pub const LIVE_COUNT: &str = "count((SELECT VALUE id FROM $parent.versions \
    WHERE (last_seen_at ?? created_at) > time::now() - 1d)) \
    AS live_count";
const FIT_WHERE: &str = "product_types CONTAINSANY $fit.types OR brand_key IN $fit.brands";
pub(super) const OWNER_WHERE: &str = "(($owner.domain AND landing_domain = $owner.domain) \
    OR (brand IN $owner.names AND !(landing_domain IN $owner.other_domains)))";

fn build_word_parts(list: &ListFilter) -> Option<String> {
    let count = list.get_search_words().len();
    let parts: Vec<String> = (0..count)
        .map(|index| format!("string::contains(search_text, $words[{index}])"))
        .collect();
    let by_type = list.find_search_type();
    let by_type = by_type.map_or("", |_| " OR product_types CONTAINS $search_type");
    (count > 0).then(|| {
        let text = parts.join(" AND ");
        format!("($search_key IN found_words{by_type} OR ({text}))")
    })
}

fn build_fit_part(filter: &AdFilter) -> Option<String> {
    let fit = filter.fit.as_ref()?;
    let mut parts = vec![FIT_WHERE.to_string()];
    for index in 0..fit.phrases.len() {
        parts.push(format!(
            "string::contains(search_text, $fit.phrases[{index}]) \
             OR string::contains(landing_text, $fit.phrases[{index}])"
        ));
    }
    Some(format!("({})", parts.join(" OR ")))
}

fn build_place_part(filter: &AdFilter) -> Option<&'static str> {
    match (filter.media, filter.countries.is_empty()) {
        (AdMedia::All, true) => None,
        (AdMedia::All, false) => Some("countries CONTAINSANY $countries"),
        (AdMedia::Video, true) => Some("has_video"),
        (AdMedia::Video, false) => Some("video_countries CONTAINSANY $countries"),
        (AdMedia::Image, true) => Some("has_image"),
        (AdMedia::Image, false) => Some("image_countries CONTAINSANY $countries"),
    }
}

pub fn build_card_where(filter: &AdFilter) -> String {
    let has_owner = filter.brand.is_some() || filter.domain.is_some();
    let list = &filter.list;
    let parts = [
        Some("tenant_id = $tenant_id".to_string()),
        list.source
            .is_some()
            .then(|| "source = $source".to_string()),
        has_owner.then(|| OWNER_WHERE.to_string()),
        filter
            .shop_domains
            .is_some()
            .then(|| "landing_domain IN $shop_domains".to_string()),
        filter
            .min_days
            .is_some()
            .then(|| "run_days >= $min_days".to_string()),
        filter
            .product
            .is_some()
            .then(|| "version_key IN $product_keys".to_string()),
        build_place_part(filter).map(str::to_string),
        build_fit_part(filter),
        build_word_parts(list),
    ];
    parts
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" AND ")
}
