pub const SHOP_LINK: &str = "(SELECT VALUE <string>record::id(id) FROM shops \
    WHERE tenant_id = $tenant_id AND string::replace(domain, 'www.', '') = $parent.landing_domain \
    LIMIT 1)[0] AS shop_id";
pub const AD_MATCH: &str =
    "(!$product OR (landing_domain = $product.domain AND string::ends_with( \
        string::replace(string::split(string::split(string::lowercase(landing_url) + '?', '?')[0] \
            + '#', '#')[0] + '|', '/|', '|'), $product.path + '|'))) \
    AND (!$countries OR countries CONTAINSANY $countries) \
    AND ($media = 'all' OR ($media = 'video' AND video_url) OR ($media = 'image' AND !video_url))";
pub const AD_FACTS: &str =
    "{ countries: countries, version_count: version_count, live_count: live_count, \
    last_seen_at: last_seen_at, days_since_seen: duration::days(time::now() - last_seen_at), \
    days_running: IF started_at THEN run_days END, \
    days_since_found: duration::days(time::now() - found_at), \
    is_stopped: checked_at != NONE AND last_seen_at + 3d < checked_at }";
const GROUP_WHERE: &str = "tenant_id = $tenant_id AND (!$source OR source = $source) \
    AND (!$owner OR ($owner.domain AND landing_domain = $owner.domain) \
        OR (brand IN $owner.names AND !(landing_domain IN $owner.other_domains))) \
    AND (!$fit OR product_types CONTAINSANY $fit.types \
        OR ($fit.brands AND string::lowercase(string::trim(brand ?? '')) IN $fit.brands) \
        OR ($fit.phrases[0] AND string::contains(fn::read_fit_text(title, brand, body, landing_url), $fit.phrases[0])) \
        OR ($fit.phrases[1] AND string::contains(fn::read_fit_text(title, brand, body, landing_url), $fit.phrases[1])) \
        OR ($fit.phrases[2] AND string::contains(fn::read_fit_text(title, brand, body, landing_url), $fit.phrases[2]))) \
    AND ($shop_domains IS NULL OR $shop_domains IS NONE OR landing_domain IN $shop_domains)";
const KEY_WHERE: &str = "tenant_id = $tenant_id AND version_key IN $keys";
const GROUP_FIELDS: &str = "version_key, count() AS version_count, \
    math::sum(IF (last_seen_at ?? created_at) > time::now() - 1d THEN 1 ELSE 0 END) AS live_count, \
    time::min(started_at) AS started_at, time::min(created_at) AS found_at, \
    time::max(created_at) AS newest_at, time::max(last_seen_at ?? created_at) AS last_seen_at, \
    time::max(checked_at) AS checked_at, \
    array::group(countries) AS countries, \
    math::min(IF image_url OR video_url OR body THEN 0 ELSE 1 END) AS empty_order";

pub fn build_groups(is_match: &str) -> String {
    build_group_query(GROUP_WHERE, is_match)
}

pub fn build_key_groups() -> String {
    build_group_query(KEY_WHERE, "true")
}

fn build_group_query(row_where: &str, is_match: &str) -> String {
    format!(
        "(SELECT * FROM (SELECT *, \
             math::max([0, duration::days(last_seen_at - (started_at ?? found_at))]) AS run_days, \
             started_at ?? found_at AS start_order \
         FROM (SELECT {GROUP_FIELDS}, math::max(IF {is_match} THEN 1 ELSE 0 END) AS match_order \
             FROM ads WHERE {row_where} GROUP BY version_key) WHERE match_order = 1) \
         WHERE !$min_days OR run_days >= $min_days)"
    )
}
