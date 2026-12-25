use serde_json::json;
use uuid::Uuid;

use super::ad_cards::build_card_query;
use super::retry::try_conflict_again;
use super::{SurrealStore, ROW_FIELDS};
use crate::domain::ad_fit::{build_ad_text, find_ad_types};
use crate::domain::ad_list::build_landing_domain;
use crate::domain::marketing::{Ad, AdDraft};
use crate::domain::port::Result;
use crate::domain::product_type::TYPES_VERSION;
use crate::domain::text_fold::fold_text;

const SAVE_AD: &str = "LET $found = (SELECT VALUE id FROM ads \
        WHERE tenant_id = $tenant_id AND source_url = $draft.source_url LIMIT 1)[0]; \
    LET $old_key = $found.version_key; \
    LET $saved = UPSERT ONLY ($found ?? type::record('ads', rand::uuid::v4())) SET \
        image_key = IF image_url = $draft.image_url THEN image_key END, \
        tenant_id = $tenant_id, source = $draft.source, source_url = $draft.source_url, \
        title = $draft.title, brand = $draft.brand, body = $draft.body, \
        landing_url = $draft.landing_url, video_url = $draft.video_url, \
        industry = $draft.industry, objective = $draft.objective, \
        like_count = $draft.like_count, click_rate = $draft.click_rate, \
        image_url = $draft.image_url, platforms = $draft.platforms ?? [], \
        started_at = IF $draft.started_at THEN <datetime>$draft.started_at END, \
        call_to_action = $draft.call_to_action, landing_domain = $landing_domain, \
        countries = array::union(countries ?? [], $draft.countries ?? []), \
        version_key = fn::build_version_key({ source: $draft.source, brand: $draft.brand, \
            landing_domain: $landing_domain, body: $draft.body, image_url: $draft.image_url, \
            source_url: $draft.source_url }), \
        search_text = $search_text, product_types = $types, types_version = $types_version, \
        created_at = created_at ?? time::now(), checked_at = time::now(), \
        last_seen_at = IF $draft.last_shown_at THEN <datetime>$draft.last_shown_at \
            ELSE time::now() END; \
    LET $new_key = $saved.version_key; \
    LET $left_key = IF $old_key AND $old_key != $new_key THEN $old_key ELSE '' END;";

fn build_card_save(name: &str) -> String {
    let card = build_card_query(&format!("version_key = ${name}"));
    format!(
        "{{ LET $card = ({card})[0]; LET $id = type::record('ad_cards', [$tenant_id, ${name}]); \
            IF $card {{ UPSERT $id CONTENT $card RETURN NONE; }} \
            ELSE {{ DELETE $id RETURN NONE; }}; }};"
    )
}

const SAVE_FOUND_WORD: &str = "FOR $id IN $ids { UPDATE type::record('ads', <uuid>$id) SET \
    found_words = array::union(found_words ?? [], [$word]) \
    WHERE tenant_id = $tenant_id RETURN NONE; }; \
    LET $keys = $ids.map(|$id| type::record('ads', <uuid>$id).version_key); \
    FOR $key IN $keys.distinct() { UPDATE type::record('ad_cards', [$tenant_id, $key]) SET \
        found_words = array::union(found_words ?? [], [$word]) RETURN NONE; };";

pub async fn save_ad_row(store: &SurrealStore, tenant_id: Uuid, draft: &AdDraft) -> Result<Ad> {
    let query = format!(
        "RETURN {{ {SAVE_AD} {} {} RETURN (SELECT {ROW_FIELDS} FROM ONLY $saved.id); }}",
        build_card_save("new_key"),
        build_card_save("left_key"),
    );
    let landing_domain = draft.landing_url.as_deref().and_then(build_landing_domain);
    let vars = json!({
        "tenant_id": tenant_id,
        "draft": draft,
        "landing_domain": landing_domain,
        "search_text": build_ad_text(draft, landing_domain.as_deref()),
        "types": find_ad_types(draft),
        "types_version": TYPES_VERSION,
    });
    let saved = try_conflict_again(|| store.find_row(&query, vars.clone())).await?;
    saved.ok_or_else(|| anyhow::anyhow!("SurrealDB returned no ad row.").into())
}

pub async fn save_word(
    store: &SurrealStore,
    tenant_id: Uuid,
    ids: &[Uuid],
    word: &str,
) -> Result<()> {
    let vars = json!({ "tenant_id": tenant_id, "ids": ids, "word": fold_text(word) });
    try_conflict_again(|| store.run(SAVE_FOUND_WORD, vars.clone())).await
}
