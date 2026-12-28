use super::*;

fn build_row((id, title): (u128, &str), rank: Option<i32>, price: i64) -> ColorRow {
    let now = DateTime::from_timestamp(1_800_000_000, 0).unwrap_or_default();
    ColorRow {
        id: Uuid::from_u128(id),
        title: title.to_string(),
        price: Some(price),
        currency: "USD".to_string(),
        sales_rank: rank,
        sold_count: None,
        is_sold_out: false,
        colors: ProductColors::default(),
        created_at: now,
        updated_at: now,
    }
}

fn save(rows: &mut [ColorRow]) -> usize {
    let changes = list_color_changes(rows);
    for change in &changes {
        for row in rows.iter_mut().filter(|row| row.id == change.id) {
            row.colors = change.colors;
        }
    }
    changes.len()
}

fn list_shown(rows: &[ColorRow]) -> Vec<(u128, Option<i64>, Option<i64>)> {
    let shown = rows.iter().filter(|row| !row.colors.is_extra_color);
    let build = |row: &ColorRow| {
        let colors = row.colors;
        (row.id.as_u128(), colors.color_count, colors.from_price)
    };
    shown.map(build).collect()
}

#[test]
fn show_best_color() {
    let mut rows = [
        build_row((1, "Harbor Sweater"), Some(9), 5_800),
        build_row((2, "harbor sweater"), Some(4), 6_400),
        build_row((3, "Harbor Sweater"), None, 6_400),
        build_row((4, "Mug"), Some(1), 1_200),
    ];
    assert_eq!(save(&mut rows), 3);
    assert_eq!(
        list_shown(&rows),
        [(2, Some(3), Some(5_800)), (4, None, None)]
    );
    assert_eq!(save(&mut rows), 0);
}

#[test]
fn show_open_color() {
    let mut rows = [
        build_row((1, "Tee"), Some(1), 2_000),
        build_row((2, "Tee"), Some(7), 2_000),
    ];
    rows[0].is_sold_out = true;
    save(&mut rows);
    assert_eq!(list_shown(&rows), [(2, Some(2), None)]);
    rows[0].is_sold_out = false;
    save(&mut rows);
    assert_eq!(list_shown(&rows), [(1, Some(2), None)]);
}

#[test]
fn hide_old_color() {
    let mut rows = [
        build_row((1, "Tee"), Some(1), 2_000),
        build_row((2, "Tee"), Some(7), 2_500),
    ];
    rows[0].updated_at -= Duration::days(8);
    save(&mut rows);
    assert_eq!(list_shown(&rows), [(2, None, None)]);
}

#[test]
fn split_other_currency() {
    let mut rows = [
        build_row((1, "Tee"), Some(1), 2_000),
        build_row((2, "Tee"), Some(2), 2_000),
        build_row((3, "Gift card"), Some(3), 2_000),
        build_row((4, "Gift card"), Some(4), 5_000),
    ];
    rows[1].currency = "EUR".to_string();
    assert_eq!(save(&mut rows), 0);
}
