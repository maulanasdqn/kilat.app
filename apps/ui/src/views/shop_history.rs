use crate::api::shop_types::ShopSnapshot;

pub type ChartPoint = (i64, String);

pub fn list_changes(snapshots: &[ShopSnapshot]) -> Vec<ChartPoint> {
    let known = snapshots
        .iter()
        .filter_map(|row| Some((row.product_count?, row.captured_at.clone())));
    let points: Vec<ChartPoint> = known.collect();
    let has_change = points.windows(2).any(|pair| pair[0].0 != pair[1].0);
    if has_change {
        return points;
    }
    Vec::new()
}

#[cfg(test)]
#[path = "shop_history_tests.rs"]
mod tests;
