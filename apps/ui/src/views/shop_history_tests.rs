use super::*;

fn build_days(counts: &[Option<i64>]) -> Vec<ShopSnapshot> {
    let rows = counts.iter().enumerate().map(|(day, count)| {
        serde_json::json!({
            "product_count": count, "captured_at": format!("2026-12-0{}T06:00:00Z", day + 1),
        })
    });
    rows.map(|row| serde_json::from_value(row).expect("The day is not valid."))
        .collect()
}

#[test]
fn hide_chart_without_change() {
    assert!(list_changes(&[]).is_empty());
    assert!(list_changes(&build_days(&[Some(14)])).is_empty());
    assert!(list_changes(&build_days(&[Some(14), None, Some(14)])).is_empty());
    assert_eq!(list_changes(&build_days(&[Some(14), Some(15)])).len(), 2);
}
