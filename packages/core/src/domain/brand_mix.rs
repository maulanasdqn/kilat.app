use std::collections::HashMap;

pub const MIX_WINDOW: usize = 200;
const BRAND_TURN: usize = 2;

pub fn sort_by_brand_turn<T>(rows: Vec<T>, brand_of: impl Fn(&T) -> String) -> Vec<T> {
    let mut rows = rows;
    let rest = rows.split_off(rows.len().min(MIX_WINDOW));
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut turns: Vec<(usize, T)> = rows
        .into_iter()
        .map(|row| {
            let count = seen.entry(brand_of(&row)).or_default();
            let turn = *count / BRAND_TURN;
            *count += 1;
            (turn, row)
        })
        .collect();
    turns.sort_by_key(|(turn, _)| *turn);
    turns.into_iter().map(|(_, row)| row).chain(rest).collect()
}

#[cfg(test)]
#[path = "brand_mix_tests.rs"]
mod tests;
