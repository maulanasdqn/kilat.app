use serde_json::{json, Value};
use uuid::Uuid;

use super::SurrealStore;
use crate::domain::port::Result;
use crate::domain::product_fit::ProductFit;

pub const FIT_WHERE: &str = " AND (shop_id IN $fit_shops OR shop_id IN $near_shops \
    OR ($fit_pattern AND string::matches(title_text ?? '', <regex>($fit_pattern ?? ''))))";
const NEAR_SHOPS: &str = "LET $by_text = (SELECT VALUE <string>record::id(id) FROM shops \
        WHERE tenant_id = $tenant_id AND ( \
            (niches ?? []).map(|$niche: any| string::lowercase($niche)) CONTAINSANY $fit_niches \
            OR string::matches(string::lowercase(array::join( \
                [name, description ?? '', array::join(niches ?? [], '\\n')], '\\n')), \
                <regex>$fit_pattern))); \
    LET $by_title = (SELECT VALUE shop_id FROM (SELECT shop_id, count() AS total, \
            math::sum(IF string::matches(title_text ?? '', <regex>$fit_pattern) \
                THEN 1 ELSE 0 END) AS fit_count \
        FROM products WHERE tenant_id = $tenant_id AND shop_id GROUP BY shop_id) \
        WHERE fit_count * 4 >= total); \
    RETURN array::union($by_text, $by_title)";

pub async fn build_fit_vars(
    store: &SurrealStore,
    tenant_id: Uuid,
    fit: Option<&ProductFit>,
) -> Result<Value> {
    let Some(fit) = fit else {
        return Ok(json!({ "fit_shops": [] }));
    };
    let mut vars = json!({
        "tenant_id": tenant_id,
        "fit_shops": fit.shop_ids,
        "fit_niches": fit.matcher.list_niches(),
        "fit_pattern": fit.matcher.build_pattern(),
    });
    let has_pattern = vars["fit_pattern"].is_string();
    vars["near_shops"] = json!([]);
    if has_pattern {
        vars["near_shops"] = store.load_value(NEAR_SHOPS, vars.clone()).await?;
    }
    Ok(vars)
}
