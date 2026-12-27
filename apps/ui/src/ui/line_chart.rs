pub struct ChartBox {
    pub width: f64,
    pub height: f64,
    pub padding: f64,
}

fn get_value_range(values: &[i64]) -> (f64, f64) {
    let lowest = values.iter().copied().min().unwrap_or(0) as f64;
    let highest = values.iter().copied().max().unwrap_or(0) as f64;
    (lowest, (highest - lowest).max(1.0))
}

pub fn build_line_values(values: &[i64]) -> Vec<i64> {
    match values {
        [single] => vec![*single, *single],
        _ => values.to_vec(),
    }
}

pub fn list_chart_points(values: &[i64], chart: &ChartBox) -> Vec<(f64, f64)> {
    let inner_width = chart.width - chart.padding * 2.0;
    let inner_height = chart.height - chart.padding * 2.0;
    let (lowest, span) = get_value_range(values);
    let is_flat = values.iter().all(|value| Some(value) == values.first());
    let step = inner_width / (values.len().max(2) - 1) as f64;
    let place = |(position, value): (usize, &i64)| {
        let x = chart.padding + step * position as f64;
        let ratio = if is_flat {
            0.5
        } else {
            (*value as f64 - lowest) / span
        };
        (x, chart.padding + inner_height * (1.0 - ratio))
    };
    values.iter().enumerate().map(place).collect()
}

#[cfg(test)]
#[path = "line_chart_tests.rs"]
mod tests;
